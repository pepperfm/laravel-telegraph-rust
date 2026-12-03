use crate::{Chat, ChatId, Error, TelegraphBot, TelegraphChat};
use laravel::notification;
use laravel_queue::queue::delivery::Refused;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy)]
pub struct TelegraphChannel;

/// Destinations are explicit: database row IDs and Telegram IDs never alias.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TelegraphRoute {
    StoredChat { row_id: i64 },
    DirectChat { bot_id: i64, chat_id: i64 },
}

impl TelegraphRoute {
    async fn client(self) -> laravel::Result<Chat> {
        match self {
            Self::StoredChat { row_id } if row_id <= 0 => Err(terminal_failure("Invalid Telegraph chat row ID")),
            Self::DirectChat { bot_id, chat_id } if bot_id <= 0 || chat_id == 0 => {
                Err(terminal_failure("Invalid Telegraph direct route"))
            }
            Self::StoredChat { row_id } => {
                let chat = TelegraphChat::query()
                    .use_write_connection()
                    .find(row_id)
                    .await?
                    .ok_or_else(|| terminal_failure("Telegraph notification chat no longer exists"))?;
                chat.client().await
            }
            Self::DirectChat { bot_id, chat_id } => {
                let bot = TelegraphBot::query()
                    .use_write_connection()
                    .find(bot_id)
                    .await?
                    .ok_or_else(|| terminal_failure("Telegraph notification bot no longer exists"))?;
                Ok(bot.client().await?.chat(ChatId(chat_id)))
            }
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TelegraphMessage {
    pub text: String,
}

impl TelegraphMessage {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }
}

// Use the native notification pipeline for an explicit destination without requiring
// an application-specific notifiable or a second durable job format.
impl notification::Receives<TelegraphChannel> for TelegraphRoute {
    fn route(&self) -> Option<TelegraphRoute> {
        Some(*self)
    }
}

#[notification]
impl TelegraphMessage {
    #[via(TelegraphChannel)]
    fn telegram(&self, _: &TelegraphRoute) -> TelegraphMessage {
        self.clone()
    }
}

/// A terminal queued delivery failure retaining the original safe classification.
#[derive(Debug, thiserror::Error)]
#[error("{error}")]
pub struct DeliveryFailure {
    pub error: Error,
    #[source]
    refused: Refused,
}

#[notification::channel(name = "telegraph")]
impl TelegraphChannel {
    async fn send(route: TelegraphRoute, message: TelegraphMessage) -> laravel::Result<()> {
        route
            .client()
            .await?
            .message(message.text)
            .send()
            .await
            .map_err(delivery_failure)?;
        Ok(())
    }
}

fn terminal_failure(message: impl Into<String>) -> laravel::Error {
    laravel::Error::new(500, Refused(message.into()))
}

fn delivery_failure(error: Error) -> laravel::Error {
    // Laravel's fixed backoff cannot guarantee safe retry or honor arbitrary retry_after.
    let refused = Refused("Telegraph delivery requires explicit retry decision".into());
    laravel::Error::new(500, DeliveryFailure { error, refused })
}

#[cfg(test)]
mod tests {
    use super::*;
    use laravel_queue::queue::delivery::refused;

    #[test]
    fn ambiguous_and_rejected_sends_do_not_retry() {
        for error in [
            Error::Transport,
            Error::InvalidResponse,
            Error::RateLimited(120),
            Error::Rejected("chat not found".into()),
            Error::ChatMigrated(-100123),
        ] {
            let expected = error.to_string();
            let failure = delivery_failure(error);
            assert!(refused(&failure));
            let original = &failure.downcast_ref::<DeliveryFailure>().unwrap().error;
            assert_eq!(original.to_string(), expected);
        }
        let failure = delivery_failure(Error::RateLimited(120));
        assert!(matches!(
            failure.downcast_ref::<DeliveryFailure>().unwrap().error,
            Error::RateLimited(120)
        ));
    }

    #[test]
    fn queued_routes_are_disjoint_and_round_trip() {
        for (route, expected) in [
            (
                TelegraphRoute::StoredChat { row_id: 17 },
                serde_json::json!({"kind":"stored_chat","row_id":17}),
            ),
            (
                TelegraphRoute::DirectChat { bot_id: 1, chat_id: 17 },
                serde_json::json!({"kind":"direct_chat","bot_id":1,"chat_id":17}),
            ),
        ] {
            let value = serde_json::to_value(route).unwrap();
            assert_eq!(value, expected);
            assert_eq!(serde_json::from_value::<TelegraphRoute>(value).unwrap(), route);
        }
        assert!(serde_json::from_value::<TelegraphRoute>(serde_json::json!({"chat_id":17})).is_err());
    }
}
