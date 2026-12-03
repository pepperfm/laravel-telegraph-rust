use crate::{ChatId, telegram_types::UserId};
use laravel::{cache::Repository, time::ToSpan};
use serde::{Serialize, de::DeserializeOwned};

/// Opt-in, expiring state on a caller-selected Laravel cache store.
/// Keys and values must not contain credentials.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StateScope {
    Bot {
        bot_id: i64,
    },
    Chat {
        bot_id: i64,
        chat_id: ChatId,
    },
    User {
        bot_id: i64,
        chat_id: ChatId,
        user_id: UserId,
    },
}

impl StateScope {
    fn key(self, key: &str) -> laravel::Result<String> {
        if key.is_empty()
            || key.len() > 100
            || !key
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
        {
            return Err(laravel::Error::msg("Invalid Telegraph state key"));
        }
        let prefix = match self {
            Self::Bot { bot_id } if bot_id > 0 => format!("bot:{bot_id}"),
            Self::Chat { bot_id, chat_id } if bot_id > 0 && chat_id.0 != 0 => {
                format!("bot:{bot_id}:chat:{}", chat_id.0)
            }
            Self::User {
                bot_id,
                chat_id,
                user_id,
            } if bot_id > 0 && chat_id.0 != 0 && user_id.0 != 0 => {
                format!("bot:{bot_id}:chat:{}:user:{}", chat_id.0, user_id.0)
            }
            _ => return Err(laravel::Error::msg("Invalid Telegraph state scope")),
        };
        Ok(format!("telegraph:state:{prefix}:{key}"))
    }

    pub async fn get<T: DeserializeOwned>(self, cache: &Repository, key: &str) -> laravel::Result<Option<T>> {
        cache
            .get(&self.key(key)?)
            .await
            .map_err(|_| laravel::Error::msg("Could not read Telegraph state"))
    }
    pub async fn put(
        self,
        cache: &Repository,
        key: &str,
        value: impl Serialize,
        ttl_seconds: i64,
    ) -> laravel::Result<()> {
        if !(1..=31_536_000).contains(&ttl_seconds) {
            return Err(laravel::Error::msg(
                "Telegraph state TTL must be between 1 second and 365 days",
            ));
        }
        cache
            .put(&self.key(key)?, value, ttl_seconds.seconds())
            .await
            .map_err(|_| laravel::Error::msg("Could not write Telegraph state"))
    }
    pub async fn forget(self, cache: &Repository, key: &str) -> laravel::Result<bool> {
        cache
            .forget(&self.key(key)?)
            .await
            .map_err(|_| laravel::Error::msg("Could not delete Telegraph state"))
    }
}
