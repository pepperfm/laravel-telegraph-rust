use laravel::{
    axum::{
        body::Bytes,
        http::{HeaderMap, StatusCode},
    },
    container::Inject,
    prelude::Params,
};

use crate::provider::WebhookHandler;
use crate::{Command, TelegraphBot, TelegraphConfig, Update, parse_command, verify_webhook_secret};
use teloxide_core::types::{AllowedUpdate, Chat as TelegramChat, UpdateKind};

/// An authenticated update scoped to one configured bot.
/// The application decides which updates may change application state.
pub struct WebhookContext {
    pub bot: TelegraphBot,
    pub update: Update,
}

impl WebhookContext {
    pub fn chat(&self) -> Option<&TelegramChat> {
        self.update.chat()
    }

    pub fn command(&self, bot_username: &str) -> Option<Command<'_>> {
        match &self.update.kind {
            UpdateKind::Message(message) => parse_command(message.text()?, bot_username),
            _ => None,
        }
    }
}

/// POST /api/telegraph/{bot_id}/webhook (subject to the application's API prefix).
pub async fn receive_webhook(
    Params(bot_id): Params<i64>,
    headers: HeaderMap,
    body: Bytes,
) -> laravel::Result<StatusCode> {
    let config = laravel::config();
    let config = config.section::<TelegraphConfig>();
    let provided = headers
        .get("x-telegram-bot-api-secret-token")
        .and_then(|v| v.to_str().ok());
    if !config
        .secret(bot_id)
        .is_some_and(|expected| verify_webhook_secret(expected, provided))
    {
        return Err(laravel::abort(404));
    }
    let Some(update) = decode_update(&body)? else {
        return Ok(StatusCode::NO_CONTENT);
    };
    let bot = TelegraphBot::find(bot_id).await?.ok_or_else(|| laravel::abort(404))?;
    let handler: Inject<WebhookHandler> = laravel::resolve().await?;
    (handler.0)(WebhookContext { bot, update }).await?;
    Ok(StatusCode::NO_CONTENT)
}

// Telegram updates have exactly one payload field in addition to update_id.
// teloxide deliberately swallows payload decoding errors, so inspect the envelope first.
fn decode_update(body: &[u8]) -> laravel::Result<Option<Update>> {
    let value: serde_json::Value = serde_json::from_slice(body).map_err(|_| laravel::abort(400))?;
    let fields = value.as_object().ok_or_else(|| laravel::abort(400))?;
    if fields.len() != 2
        || fields
            .get("update_id")
            .and_then(|id| id.as_u64())
            .is_none_or(|id| id == 0 || id > u32::MAX as u64)
    {
        return Err(laravel::abort(400));
    }
    let kind = fields
        .keys()
        .find(|key| key.as_str() != "update_id")
        .ok_or_else(|| laravel::abort(400))?;
    if !fields[kind].is_object() {
        return Err(laravel::abort(400));
    }
    if serde_json::from_value::<AllowedUpdate>(serde_json::Value::String(kind.clone())).is_err() {
        return Ok(None);
    }
    let update: Update = serde_json::from_slice(body).map_err(|_| laravel::abort(400))?;
    if matches!(update.kind, UpdateKind::Error(_)) {
        return Err(laravel::abort(400));
    }
    Ok(Some(update))
}
