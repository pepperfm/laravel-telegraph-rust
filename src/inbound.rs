use laravel::{
    axum::{
        body::{Bytes, to_bytes},
        extract::Request,
        http::{HeaderMap, StatusCode},
    },
    container::Inject,
    prelude::Params,
};

use crate::provider::WebhookHandler;
use crate::{Command, InvalidRequest, TelegraphBot, TelegraphConfig, Update, parse_command, verify_webhook_secret};
use serde::de::{Deserialize, Deserializer, MapAccess, Visitor};
use serde_json::{Map, Value};
use teloxide_core::types::{
    AllowedUpdate, BusinessConnectionId, BusinessMessagesDeleted, Chat as TelegramChat, MessageId, UpdateId,
    UpdateKind, User,
};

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

    /// Native user field; may be a compatibility placeholder for a chat sender.
    /// Check sender_chat() before using this as a user identity.
    pub fn sender(&self) -> Option<&User> {
        self.update.from()
    }

    /// Chat acting as sender, distinct from the conversation and the author
    /// of an original message attached to a callback query.
    pub fn sender_chat(&self) -> Option<&TelegramChat> {
        match &self.update.kind {
            UpdateKind::Message(m)
            | UpdateKind::EditedMessage(m)
            | UpdateKind::ChannelPost(m)
            | UpdateKind::EditedChannelPost(m)
            | UpdateKind::BusinessMessage(m)
            | UpdateKind::EditedBusinessMessage(m) => m.sender_chat.as_ref(),
            UpdateKind::MessageReaction(r) => r.actor.chat(),
            UpdateKind::PollAnswer(p) => p.voter.chat(),
            _ => None,
        }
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
    authenticate(bot_id, &headers)?;
    if body.len() > MAX_WEBHOOK_BODY {
        return Err(laravel::abort(413));
    }
    dispatch_webhook(bot_id, &body).await
}

const MAX_WEBHOOK_BODY: usize = 2 * 1024 * 1024;

pub(crate) async fn receive_bounded_webhook(
    Params(bot_id): Params<i64>,
    request: Request,
) -> laravel::Result<StatusCode> {
    authenticate(bot_id, request.headers())?;
    let body = to_bytes(request.into_body(), MAX_WEBHOOK_BODY)
        .await
        .map_err(|_| laravel::abort(413))?;
    dispatch_webhook(bot_id, &body).await
}

fn authenticate(bot_id: i64, headers: &HeaderMap) -> laravel::Result<()> {
    let config = laravel::config();
    let config = config.section::<TelegraphConfig>();
    let mut provided = headers.get_all("x-telegram-bot-api-secret-token").iter();
    let first = provided.next().and_then(|v| v.to_str().ok());
    if provided.next().is_some()
        || !config
            .secret(bot_id)
            .is_some_and(|expected| verify_webhook_secret(expected, first))
    {
        return Err(laravel::abort(404));
    }
    Ok(())
}

async fn dispatch_webhook(bot_id: i64, body: &[u8]) -> laravel::Result<StatusCode> {
    let Some(update) = decode_update(body).map_err(|_| laravel::abort(400))? else {
        return Ok(StatusCode::NO_CONTENT);
    };
    let bot = TelegraphBot::find(bot_id).await?.ok_or_else(|| laravel::abort(404))?;
    let handler: Inject<WebhookHandler> = laravel::resolve().await?;
    (handler.0)(WebhookContext { bot, update }).await?;
    Ok(StatusCode::NO_CONTENT)
}

// Inspect the original envelope before the SDK deserializer can collapse duplicates.
struct Envelope(Map<String, Value>);

impl<'de> Deserialize<'de> for Envelope {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct EnvelopeVisitor;
        impl<'de> Visitor<'de> for EnvelopeVisitor {
            type Value = Envelope;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a Telegram update object with unique envelope keys")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut fields = Map::new();
                while let Some((key, value)) = map.next_entry::<String, Value>()? {
                    if fields.insert(key, value).is_some() {
                        return Err(serde::de::Error::custom("Duplicate update envelope key"));
                    }
                    if fields.len() > 2 {
                        return Err(serde::de::Error::custom("Ambiguous update envelope"));
                    }
                }
                Ok(Envelope(fields))
            }
        }
        deserializer.deserialize_map(EnvelopeVisitor)
    }
}

/// Decode one bounded Telegram update without authenticating it.
/// Unknown event types return None; malformed known updates return InvalidRequest.
/// Use the provider's authenticated route for webhooks.
pub fn decode_update(body: &[u8]) -> Result<Option<Update>, InvalidRequest> {
    let invalid = || InvalidRequest::new("Malformed Telegram update");
    if body.len() > MAX_WEBHOOK_BODY {
        return Err(invalid());
    }
    let Envelope(fields) = serde_json::from_slice(body).map_err(|_| invalid())?;
    if fields.len() != 2 {
        return Err(invalid());
    }
    let id = fields
        .get("update_id")
        .and_then(Value::as_u64)
        .and_then(|id| u32::try_from(id).ok())
        .filter(|id| *id != 0)
        .ok_or_else(invalid)?;
    let kind = fields
        .keys()
        .find(|key| key.as_str() != "update_id")
        .ok_or_else(invalid)?;
    let payload = &fields[kind];
    if !payload.is_object() {
        return Err(invalid());
    }
    if serde_json::from_value::<AllowedUpdate>(Value::String(kind.clone())).is_err() {
        return Ok(None);
    }
    // SDK 0.13 expects MessageId objects, but Bot API supplies integers here.
    if kind == "deleted_business_messages" {
        return Ok(Some(Update {
            id: UpdateId(id),
            kind: UpdateKind::DeletedBusinessMessages(
                serde_json::from_slice::<DeletedBusinessEnvelope>(body)
                    .map_err(|_| invalid())?
                    .deleted_business_messages
                    .into_native()?,
            ),
        }));
    }
    // SDK 0.13 assumes an actor/voter exists in these two deserializers.
    let actor_fields = match kind.as_str() {
        "message_reaction" => Some(["user", "actor_chat"]),
        "poll_answer" => Some(["user", "voter_chat"]),
        _ => None,
    };
    if actor_fields.is_some_and(|keys| !keys.iter().any(|key| payload.get(key).is_some_and(Value::is_object))) {
        return Err(invalid());
    }
    let update: Update = serde_json::from_slice(body).map_err(|_| invalid())?;
    if matches!(update.kind, UpdateKind::Error(_)) {
        return Err(invalid());
    }
    Ok(Some(update))
}

// Deserialize the original JSON directly to reject duplicate known fields.
#[derive(serde::Deserialize)]
struct DeletedBusinessEnvelope {
    deleted_business_messages: DeletedBusinessWire,
}

#[derive(serde::Deserialize)]
struct DeletedBusinessWire {
    business_connection_id: BusinessConnectionId,
    chat: TelegramChat,
    message_ids: Vec<i32>,
}

impl DeletedBusinessWire {
    fn into_native(self) -> Result<BusinessMessagesDeleted, InvalidRequest> {
        if self.message_ids.iter().any(|id| *id <= 0) {
            return Err(InvalidRequest::new("Malformed deleted business messages"));
        }
        Ok(BusinessMessagesDeleted {
            business_connection_id: self.business_connection_id,
            chat: self.chat,
            message_ids: self.message_ids.into_iter().map(MessageId).collect(),
        })
    }
}

/// A retained SDK error is ignorable only when its original envelope is
/// unambiguous and identifies an event type not supported by this SDK.
pub(crate) fn is_unknown_sdk_error(update: &Update) -> bool {
    let UpdateKind::Error(raw) = &update.kind else {
        return false;
    };
    let Some(fields) = raw.as_object() else {
        return false;
    };
    if update.id.0 == 0
        || fields.len() != 2
        || fields.get("update_id").and_then(Value::as_u64) != Some(u64::from(update.id.0))
    {
        return false;
    }
    fields
        .iter()
        .find(|(key, _)| key.as_str() != "update_id")
        .is_some_and(|(key, payload)| {
            !key.is_empty()
                && payload.is_object()
                && serde_json::from_value::<AllowedUpdate>(Value::String(key.clone())).is_err()
        })
}

/// The SDK preserves raw error updates from getUpdates. Recover only the
/// known integer-ID incompatibility, leaving other errors for the caller.
pub(crate) fn normalize_polled_update(update: &mut Update) {
    if let UpdateKind::Error(raw) = &update.kind
        && raw.as_object().is_some_and(|fields| fields.len() == 2)
        && raw.get("update_id").and_then(Value::as_u64) == Some(u64::from(update.id.0))
        && let Some(payload) = raw.get("deleted_business_messages")
        && let Ok(wire) = serde_json::from_value::<DeletedBusinessWire>(payload.clone())
        && let Ok(event) = wire.into_native()
    {
        update.kind = UpdateKind::DeletedBusinessMessages(event);
    }
}
