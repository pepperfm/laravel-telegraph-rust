use laravel::{
    db,
    model::{BelongsTo, model},
    time::Timestamp,
};
use serde_json::Value;

use crate::{Chat, ChatId, Telegraph, TelegraphConfig};

/// Public bot metadata. Credentials are deliberately not part of this model:
/// Laravel's model macro derives Debug even on serde-skipped fields.
#[model(table = "telegraph_bots")]
pub struct TelegraphBot {
    pub id: i64,
    pub name: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl TelegraphBot {
    /// Persist credentials without including them in the model or error messages.
    pub async fn register(token: &str, name: Option<&str>) -> laravel::Result<Self> {
        if token.split_once(':').is_none_or(|(id, key)| {
            id.is_empty()
                || !id.bytes().all(|c| c.is_ascii_digit())
                || key.is_empty()
                || !key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
        }) || token.len() > 255
        {
            return Err(laravel::Error::msg("Invalid Telegram bot credential format"));
        }
        let id = db::query!("INSERT INTO telegraph_bots (token, name, created_at, updated_at) VALUES ({token}, {name}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP) RETURNING id")
            .scalar::<i64>().await
            .map_err(|_| laravel::Error::msg("Could not register Telegraph bot"))?
            .ok_or_else(|| laravel::Error::msg("Telegraph bot registration returned no ID"))?;
        Self::find(id)
            .await?
            .ok_or_else(|| laravel::Error::msg("Registered Telegraph bot not found"))
    }

    /// Resolve credentials at the point of use; never serialize them into jobs.
    pub async fn client(&self) -> laravel::Result<Telegraph> {
        let id = self.id;
        let credential: Option<String> = db::query!("SELECT token FROM telegraph_bots WHERE id = {id}")
            .scalar::<String>()
            .await?;
        let credential = credential
            .filter(|value| !value.is_empty())
            .ok_or_else(|| laravel::Error::msg("Telegraph bot credential is missing"))?;
        let config = laravel::config();
        let settings = config.section::<TelegraphConfig>();
        let mut bot = teloxide_core::Bot::new(credential);
        if let Some(url) = &settings.api_url {
            bot = bot.set_api_url(url.clone());
        }
        Ok(Telegraph::from_bot(bot)
            .with_polling_http_timeout(std::time::Duration::from_secs(17))
            .default_parse_mode(settings.default_parse_mode)
            .with_attachment_limits(settings.attachment_limits.clone()))
    }
}

/// Matches the existing StreamsPanel schema without requiring new columns.
#[model(table = "telegraph_chats")]
pub struct TelegraphChat {
    pub id: i64,
    pub chat_id: String,
    pub name: String,
    #[column("type")]
    pub chat_type: Option<String>,
    pub from_user: Option<Value>,
    pub telegraph_bot_id: i64,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    #[belongs_to(foreign_key = "telegraph_bot_id")]
    pub bot: BelongsTo<TelegraphBot>,
}

impl TelegraphChat {
    pub async fn client(&self) -> laravel::Result<Chat> {
        let chat_id = self
            .chat_id
            .parse::<i64>()
            .map_err(|_| laravel::Error::msg("Invalid numeric Telegram chat ID"))?;
        let bot = TelegraphBot::find(self.telegraph_bot_id)
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        Ok(bot.client().await?.chat(ChatId(chat_id)))
    }
}
