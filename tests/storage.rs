use laravel::{cache, testing::prelude::*};
use laravel_telegraph::{ChatId, StateScope, telegram_types::UserId};
use serde_json::json;
use std::time::Duration;

fn app() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .create()
}

#[laravel::test(app = app)]
async fn namespace_ttl_serialization_and_delete(app: Application) -> laravel::Result<()> {
    let cache = cache::store("memory")?;
    let scopes = [
        StateScope::Bot { bot_id: 1 },
        StateScope::Bot { bot_id: 2 },
        StateScope::Chat {
            bot_id: 1,
            chat_id: ChatId(-123),
        },
        StateScope::Chat {
            bot_id: 2,
            chat_id: ChatId(-123),
        },
        StateScope::User {
            bot_id: 1,
            chat_id: ChatId(-123),
            user_id: UserId(4),
        },
        StateScope::User {
            bot_id: 1,
            chat_id: ChatId(-123),
            user_id: UserId(5),
        },
        StateScope::User {
            bot_id: 1,
            chat_id: ChatId(-124),
            user_id: UserId(4),
        },
    ];
    for (i, scope) in scopes.iter().enumerate() {
        scope.put(&cache, "step", json!({"value":i}), 10).await?;
    }
    for (i, scope) in scopes.iter().enumerate() {
        assert_eq!(
            scope.get::<serde_json::Value>(&cache, "step").await?,
            Some(json!({"value":i}))
        );
    }
    assert!(scopes[0].get::<i64>(&cache, "step").await.is_err());
    assert!(scopes[0].put(&cache, "bad:key", 1, 10).await.is_err());
    assert!(scopes[0].put(&cache, "step", 1, 0).await.is_err());
    assert!(scopes[0].put(&cache, "step", 1, i64::MAX).await.is_err());
    assert!(scopes[0].forget(&cache, "step").await?);
    assert!(!scopes[0].forget(&cache, "step").await?);
    assert!(scopes[1].get::<serde_json::Value>(&cache, "step").await?.is_some());
    app.travel(Duration::from_secs(11));
    assert!(scopes[1].get::<serde_json::Value>(&cache, "step").await?.is_none());
    Ok(())
}

struct FailedCache;

impl laravel::cache::Store for FailedCache {
    async fn get(&self, _: &str) -> laravel::Result<Option<String>> {
        Err(laravel::Error::msg("backend private detail"))
    }

    async fn put(&self, _: &str, _: String, _: Duration) -> laravel::Result<()> {
        Err(laravel::Error::msg("backend private detail"))
    }

    async fn add(&self, _: &str, _: String, _: Duration) -> laravel::Result<bool> {
        Err(laravel::Error::msg("backend private detail"))
    }

    async fn increment(&self, _: &str, _: i64) -> laravel::Result<Option<i64>> {
        Err(laravel::Error::msg("backend private detail"))
    }

    async fn forget(&self, _: &str) -> laravel::Result<bool> {
        Err(laravel::Error::msg("backend private detail"))
    }

    async fn flush(&self) -> laravel::Result<()> {
        Err(laravel::Error::msg("backend private detail"))
    }
}

#[laravel::test(app = app)]
async fn backend_errors_are_sanitized_and_invalid_scopes_are_rejected(_app: Application) -> laravel::Result<()> {
    cache::manager().add_store("failed", FailedCache);
    let failing = cache::store("failed")?;
    let scope = StateScope::Bot { bot_id: 1 };
    for error in [
        scope.get::<String>(&failing, "key").await.unwrap_err(),
        scope.put(&failing, "key", 1, 10).await.unwrap_err(),
        scope.forget(&failing, "key").await.unwrap_err(),
    ] {
        assert!(!format!("{error} {error:?}").contains("backend private detail"));
    }
    let memory = cache::store("memory")?;
    for scope in [
        StateScope::Bot { bot_id: 0 },
        StateScope::Bot { bot_id: -1 },
        StateScope::Chat {
            bot_id: 1,
            chat_id: ChatId(0),
        },
        StateScope::User {
            bot_id: 1,
            chat_id: ChatId(-1),
            user_id: UserId(0),
        },
    ] {
        assert!(scope.get::<String>(&memory, "key").await.is_err());
        assert!(scope.put(&memory, "key", 1, 10).await.is_err());
        assert!(scope.forget(&memory, "key").await.is_err());
    }
    Ok(())
}
