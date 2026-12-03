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
        let identity = credential_identity(token)?;
        let connection = db::default_connection().map_err(|_| model_error("Could not register Telegraph bot"))?;
        connection.transaction(async |tx| {
            // Serialize package registrations of the same Telegram identity without a schema change.
            db::query!(tx, "SELECT 1 FROM pg_advisory_xact_lock(hashtext('laravel-telegraph:bot'), hashtext({identity}))")
                .scalar::<i32>().await?;
            let exists = db::query!(tx, "SELECT id FROM telegraph_bots WHERE split_part(token, ':', 1) = {identity} LIMIT 1")
                .scalar::<i64>().await?;
            if exists.is_some() {
                return Err(model_error("Telegram bot identity already registered"));
            }
            db::query!(tx, "INSERT INTO telegraph_bots (token, name, created_at, updated_at) VALUES ({token}, {name}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP) RETURNING id, name, created_at, updated_at")
                .insert_returning_as::<Self>().await?
                .ok_or_else(|| model_error("Telegraph bot registration returned no row"))
        }).await.map_err(|_| model_error("Could not register Telegraph bot"))
    }

    /// Lookup by the Telegram bot identity, not the database primary key.
    pub async fn find_by_telegram_id(id: u64) -> laravel::Result<Option<Self>> {
        let identity = id.to_string();
        let mut bots = db::query!("SELECT id, name, created_at, updated_at FROM telegraph_bots WHERE split_part(token, ':', 1) = {identity} LIMIT 2")
            .use_write_connection()
            .select_as::<Self>()
            .await
            .map_err(|_| model_error("Could not find Telegraph bot"))?;
        if bots.len() > 1 {
            return Err(model_error("Ambiguous Telegram bot identity"));
        }
        Ok(bots.pop())
    }

    /// Replace the credential for the same Telegram identity in a single database update.
    pub async fn rotate_token(&self, token: &str) -> laravel::Result<()> {
        let identity = credential_identity(token)?;
        let id = self.id;
        let changed = db::query!("UPDATE telegraph_bots SET token = {token}, updated_at = CURRENT_TIMESTAMP WHERE id = {id} AND split_part(token, ':', 1) = {identity} RETURNING id")
            .update_returning_as::<i64>().await.map_err(|_| model_error("Could not rotate Telegraph bot credential"))?;
        changed.ok_or_else(|| model_error("Telegraph bot missing or credential identity differs"))?;
        Ok(())
    }

    pub async fn rename(&self, name: Option<&str>) -> laravel::Result<Self> {
        let id = self.id;
        db::query!("UPDATE telegraph_bots SET name = {name}, updated_at = CURRENT_TIMESTAMP WHERE id = {id} RETURNING id, name, created_at, updated_at")
            .update_returning_as::<Self>()
            .await
            .map_err(|_| model_error("Could not update Telegraph bot"))?
            .ok_or_else(|| model_error("Telegraph bot not found"))
    }

    pub async fn find_chat(&self, chat_id: ChatId) -> laravel::Result<Option<TelegraphChat>> {
        TelegraphChat::find_by_telegram_id(self.id, chat_id).await
    }

    /// Explicit registration; duplicates fail without overwriting existing metadata.
    pub async fn register_chat(
        &self,
        chat_id: ChatId,
        name: &str,
        chat_type: Option<&str>,
        from_user: Option<Value>,
    ) -> laravel::Result<TelegraphChat> {
        TelegraphChat::register(self.id, chat_id, name, chat_type, from_user).await
    }

    /// Resolve credentials at the point of use; never serialize them into jobs.
    pub async fn client(&self) -> laravel::Result<Telegraph> {
        let id = self.id;
        let credential: Option<String> = db::query!("SELECT token FROM telegraph_bots WHERE id = {id}")
            .use_write_connection()
            .scalar::<String>()
            .await
            .map_err(|_| model_error("Could not resolve Telegraph bot credential"))?;
        let credential = credential
            .filter(|value| !value.is_empty())
            .ok_or_else(|| laravel::Error::msg("Telegraph bot credential is missing"))?;
        let config = laravel::config();
        let settings = config.section::<TelegraphConfig>();
        let mut client =
            Telegraph::try_new(credential).map_err(|_| model_error("Could not initialize Telegraph client"))?;
        if let Some(url) = &settings.api_url {
            client.bot = client.bot.set_api_url(url.clone());
        }
        Ok(client
            .default_parse_mode(settings.default_parse_mode)
            .with_attachment_limits(settings.attachment_limits.clone()))
    }
}

fn model_error(message: &'static str) -> laravel::Error {
    laravel::Error::msg(message)
}

fn credential_identity(token: &str) -> laravel::Result<&str> {
    let (id, key) = token
        .split_once(':')
        .ok_or_else(|| model_error("Invalid Telegram bot credential format"))?;
    if id.is_empty()
        || id.starts_with('0')
        || id.parse::<u64>().is_err()
        || !id.bytes().all(|c| c.is_ascii_digit())
        || key.is_empty()
        || !key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
        || token.len() > 255
    {
        return Err(model_error("Invalid Telegram bot credential format"));
    }
    Ok(id)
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
    pub async fn find_by_telegram_id(bot_id: i64, chat_id: ChatId) -> laravel::Result<Option<Self>> {
        let chat_id = chat_id.0.to_string();
        db::query!("SELECT id, chat_id, name, type, from_user, telegraph_bot_id, created_at, updated_at FROM telegraph_chats WHERE telegraph_bot_id = {bot_id} AND chat_id = {chat_id}")
            .use_write_connection()
            .select_one_as::<Self>()
            .await
            .map_err(|_| model_error("Could not find Telegraph chat"))
    }

    pub async fn register(
        bot_id: i64,
        chat_id: ChatId,
        name: &str,
        chat_type: Option<&str>,
        from_user: Option<Value>,
    ) -> laravel::Result<Self> {
        if bot_id <= 0 || chat_id.0 == 0 {
            return Err(model_error("Invalid Telegraph chat identity"));
        }
        let chat_id = chat_id.0.to_string();
        db::query!("INSERT INTO telegraph_chats (telegraph_bot_id, chat_id, name, type, from_user, created_at, updated_at) VALUES ({bot_id}, {chat_id}, {name}, {chat_type}, {from_user}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP) RETURNING id, chat_id, name, type, from_user, telegraph_bot_id, created_at, updated_at")
            .insert_returning_as::<Self>().await.map_err(|_| model_error("Could not register Telegraph chat"))?
            .ok_or_else(|| model_error("Registered Telegraph chat not found"))
    }

    pub async fn update_metadata(
        &self,
        name: &str,
        chat_type: Option<&str>,
        from_user: Option<Value>,
    ) -> laravel::Result<Self> {
        let id = self.id;
        db::query!("UPDATE telegraph_chats SET name = {name}, type = {chat_type}, from_user = {from_user}, updated_at = CURRENT_TIMESTAMP WHERE id = {id} RETURNING id, chat_id, name, type, from_user, telegraph_bot_id, created_at, updated_at")
            .update_returning_as::<Self>().await.map_err(|_| model_error("Could not update Telegraph chat"))?
            .ok_or_else(|| model_error("Telegraph chat not found"))
    }

    pub async fn client(&self) -> laravel::Result<Chat> {
        let chat_id = self
            .chat_id
            .parse::<i64>()
            .map_err(|_| laravel::Error::msg("Invalid numeric Telegram chat ID"))?;
        let bot = TelegraphBot::query()
            .use_write_connection()
            .find(self.telegraph_bot_id)
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        Ok(bot.client().await?.chat(ChatId(chat_id)))
    }
}
