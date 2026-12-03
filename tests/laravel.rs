use laravel::{db, foundation::ApplicationBuilder, testing::prelude::*};
use laravel_telegraph::{TelegraphBot, TelegraphChat, TelegraphConfig, TelegraphServiceProvider};

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(TelegraphServiceProvider::new().with_webhook(|context| async move {
                assert_eq!(context.bot.id, 41);
                assert_eq!(context.chat().unwrap().id.0, 123);
                assert_eq!(context.command("sp_bot").unwrap().name, "start");
                db::query!("UPDATE telegraph_chats SET name = 'handled' WHERE id = 42")
                    .statement()
                    .await?;
                Ok(())
            }));
        })
        .with_config(|config, _| {
            config
                .section_mut::<TelegraphConfig>()
                .set_webhook_secret(41, "test-secret");
        })
}

fn app_without_database() -> Application {
    configure().create()
}

#[laravel::test(app = app_without_database)]
async fn wrong_secret_is_rejected_before_database_or_json(app: Application) {
    for uri in ["/api/telegraph/41/webhook", "/api/telegraph/99/webhook"] {
        app.post(uri)
            .header("x-telegram-bot-api-secret-token", "wrong")
            .body("not json")
            .await
            .assert_status(404);
    }
    app.post("/api/telegraph/41/webhook")
        .body("not json")
        .await
        .assert_status(404);
    app.post("/api/telegraph/41/webhook")
        .header("x-telegram-bot-api-secret-token", "test-secret")
        .body("not json")
        .await
        .assert_status(400);
}

#[laravel::test(app = app_without_database)]
async fn malformed_known_updates_are_not_acknowledged(app: Application) {
    for payload in [
        json!({"update_id": 1, "message": {"text": "broken"}}),
        json!({"update_id": 2, "callback_query": {}}),
        json!({"update_id": 3, "my_chat_member": {}}),
        json!({"update_id": 4}),
        json!({"update_id": 5, "message": {}, "callback_query": {}}),
        json!({"update_id": "6", "future_event": {}}),
        json!({"update_id": 7, "future_event": null}),
    ] {
        app.post("/api/telegraph/41/webhook")
            .header("x-telegram-bot-api-secret-token", "test-secret")
            .json(payload)
            .await
            .assert_status(400);
    }
    app.post("/api/telegraph/41/webhook")
        .header("x-telegram-bot-api-secret-token", "test-secret")
        .json(json!({"update_id": 8, "future_event": {"new": true}}))
        .await
        .assert_no_content();
}

fn postgres_app() -> Application {
    let url =
        std::env::var("TELEGRAPH_TEST_DATABASE_URL").expect("Provide an explicitly isolated PostgreSQL test database");
    configure()
        .with_config(|config, _| {
            config.section_mut::<TelegraphConfig>().install_migrations = true;
        })
        .with_env("DB_CONNECTION", "pgsql")
        .with_env("DATABASE_URL", url)
        .refresh_database()
        .create()
}

#[laravel::test(app = postgres_app)]
#[ignore = "requires an isolated PostgreSQL server; set TELEGRAPH_TEST_DATABASE_URL"]
async fn postgres_models_and_authenticated_webhook(app: Application) -> laravel::Result<()> {
    db::query!("INSERT INTO telegraph_bots (id, token, name) VALUES (41, '123:TEST', 'SP')")
        .statement()
        .await?;
    db::query!("INSERT INTO telegraph_chats (id, chat_id, name, type, telegraph_bot_id) VALUES (42, '123', 'original', 'private', 41)").statement().await?;
    // A read-classified mutation would be routed to a replica on a split connection.
    db::default_connection()?.before_executing(|query| {
        if query.read && (query.sql.starts_with("INSERT INTO telegraph_") || query.sql.starts_with("UPDATE telegraph_"))
        {
            return Err(laravel::Error::msg("Mutation classified as read"));
        }
        Ok(())
    });
    let (a, b) = tokio::join!(
        TelegraphBot::register("789:FIRST", Some("A")),
        TelegraphBot::register("789:SECOND", Some("B"))
    );
    let created = match (a, b) {
        (Ok(bot), Err(_)) | (Err(_), Ok(bot)) => bot,
        other => panic!("Expected exactly one registration: {other:?}"),
    };
    assert_eq!(TelegraphBot::find_by_telegram_id(789).await?.unwrap().id, created.id);
    assert!(TelegraphBot::find_by_telegram_id(999_999).await?.is_none());
    db::query!("INSERT INTO telegraph_bots (token, name) VALUES ('789:FIXTURE_LEGACY_DUPLICATE', 'Legacy duplicate')")
        .statement()
        .await?;
    let ambiguous = TelegraphBot::find_by_telegram_id(789).await.unwrap_err();
    assert!(format!("{ambiguous}").contains("Ambiguous Telegram bot identity"));
    assert!(!format!("{ambiguous} {ambiguous:?}").contains("FIXTURE_LEGACY_DUPLICATE"));
    db::query!("DELETE FROM telegraph_bots WHERE name = 'Legacy duplicate'")
        .statement()
        .await?;
    let other = TelegraphBot::register("790:TEST", None).await?;
    let chat_id = laravel_telegraph::ChatId(-100123);
    let (a, b) = tokio::join!(
        created.register_chat(chat_id, "A", Some("channel"), None),
        created.register_chat(chat_id, "B", None, None)
    );
    let created_chat = match (a, b) {
        (Ok(chat), Err(_)) | (Err(_), Ok(chat)) => chat,
        other => panic!("Expected exactly one chat: {other:?}"),
    };
    let other_chat = other.register_chat(chat_id, "Other", None, None).await?;
    assert_ne!(created_chat.id, other_chat.id);
    assert_eq!(created.find_chat(chat_id).await?.unwrap().id, created_chat.id);
    assert_eq!(other.find_chat(chat_id).await?.unwrap().id, other_chat.id);
    let updated = created_chat
        .update_metadata("Updated", Some("channel"), Some(json!({"id":1})))
        .await?;
    assert_eq!(updated.from_user, Some(json!({"id":1})));
    assert_eq!(updated.name, "Updated");
    assert!(
        TelegraphChat::register(9999, chat_id, "Missing", None, None)
            .await
            .is_err()
    );
    assert!(created.rotate_token("790:WRONG").await.is_err());
    created.rotate_token("789:ROTATED").await?;
    assert!(TelegraphBot::register("789:DIFFERENT", None).await.is_err());
    assert_eq!(created.rename(Some("Renamed")).await?.name.as_deref(), Some("Renamed"));
    let bot = TelegraphBot::find(41).await?.unwrap();
    let chat = TelegraphChat::find(42).await?.unwrap();
    assert_eq!(chat.client().await?.id().0, 123);
    assert!(!format!("{bot:?}").contains("123:TEST"));
    assert!(serde_json::to_value(&bot).unwrap().get("token").is_none());
    let payload = json!({
        "update_id": 1,
        "message": {
            "message_id": 7, "date": 1700000000,
            "chat": {"id": 123, "type": "private", "first_name": "Test"},
            "from": {"id": 123, "is_bot": false, "first_name": "Test"},
            "text": "/start@sp_bot"
        }
    });
    app.post("/api/telegraph/41/webhook")
        .header("x-telegram-bot-api-secret-token", "wrong")
        .json(payload.clone())
        .await
        .assert_status(404);
    assert_eq!(TelegraphChat::find(42).await?.unwrap().name, "original");
    app.post("/api/telegraph/41/webhook")
        .header("x-telegram-bot-api-secret-token", "test-secret")
        .json(payload)
        .await
        .assert_no_content();
    assert_eq!(TelegraphChat::find(42).await?.unwrap().name, "handled");
    Ok(())
}

#[laravel::test(app = app_without_database)]
async fn duplicate_envelopes_and_bounded_body_are_rejected(app: Application) {
    for payload in [
        r#"{"update_id":1,"update_id":2,"future_event":{}}"#,
        r#"{"update_id":1,"future_event":{},"future_event":{}}"#,
        r#"{"update_id":1,"message":{},"message":{}}"#,
        r#"{"update_id":0,"future_event":{}}"#,
        r#"{"update_id":4294967296,"future_event":{}}"#,
        r#"{"update_id":1,"poll_answer":{"poll_id":"p","option_ids":[]}}"#,
        r#"{"update_id":1,"message_reaction":{"chat":{"id":123,"type":"private","first_name":"T"},"message_id":1,"date":1700000000,"old_reaction":[],"new_reaction":[]}}"#,
    ] {
        app.post("/api/telegraph/41/webhook")
            .header("x-telegram-bot-api-secret-token", "test-secret")
            .body(payload)
            .await
            .assert_status(400);
    }
    app.post("/api/telegraph/41/webhook")
        .header("x-telegram-bot-api-secret-token", "test-secret")
        .body("x".repeat(2 * 1024 * 1024 + 1))
        .await
        .assert_status(413);
    app.post("/api/telegraph/41/webhook")
        .header("x-telegram-bot-api-secret-token", "wrong")
        .body("x".repeat(2 * 1024 * 1024 + 1))
        .await
        .assert_status(413); // Laravel's outer LimitBody may reject before routing.
}

fn registry_postgres_app() -> Application {
    use laravel_telegraph::HandlerRegistry;
    let url =
        std::env::var("TELEGRAPH_TEST_DATABASE_URL").expect("Provide an explicitly isolated PostgreSQL test database");
    let mut registry = HandlerRegistry::new();
    registry.bot_username(41, "first_bot").unwrap();
    registry.bot_username(42, "second_bot").unwrap();
    registry
        .on_command("start", |ctx, args| async move {
            if args == "fail" {
                return Err(laravel::abort(409));
            }
            let bot = ctx.bot.id;
            db::query!("UPDATE telegraph_chats SET name = name || '-handled' WHERE telegraph_bot_id = {bot}")
                .statement()
                .await?;
            Ok(())
        })
        .unwrap();
    registry
        .on_action("go", |ctx, data| async move {
            assert!(ctx.chat().is_none());
            assert_eq!(data.get("id"), Some("42"));
            let bot = ctx.bot.id;
            db::query!("UPDATE telegraph_chats SET name = name || '-inline' WHERE telegraph_bot_id = {bot}")
                .statement()
                .await?;
            Ok(())
        })
        .unwrap();
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(TelegraphServiceProvider::new().with_registry(registry));
        })
        .with_config(|config, _| {
            let config = config.section_mut::<TelegraphConfig>();
            config.install_migrations = true;
            config.set_webhook_secret(41, "first-fixture");
            config.set_webhook_secret(42, "second-fixture");
            config.set_webhook_secret(99, "missing-fixture");
        })
        .with_env("DB_CONNECTION", "pgsql")
        .with_env("DATABASE_URL", url)
        .refresh_database()
        .create()
}

#[laravel::test(app = registry_postgres_app)]
#[ignore = "requires an isolated PostgreSQL server; set TELEGRAPH_TEST_DATABASE_URL"]
async fn registry_webhook_multi_bot_routing_and_replay(app: Application) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO telegraph_bots (id, token, name) VALUES (41, '123:FIRST', 'First'), (42, '456:SECOND', 'Second')"
    )
    .statement()
    .await?;
    db::query!("INSERT INTO telegraph_chats (id, chat_id, name, type, telegraph_bot_id) VALUES (51, '123', 'first', 'private', 41), (52, '123', 'second', 'private', 42)").statement().await?;
    let payload = json!({"update_id":1,"message":{"message_id":7,"date":1700000000,"chat":{"id":123,"type":"private","first_name":"Test"},"text":"/start@first_bot"}});
    app.post("/api/telegraph/41/webhook")
        .header("x-telegram-bot-api-secret-token", "second-fixture")
        .json(payload.clone())
        .await
        .assert_status(404);
    app.post("/api/telegraph/99/webhook")
        .header("x-telegram-bot-api-secret-token", "missing-fixture")
        .json(payload.clone())
        .await
        .assert_status(404);
    app.post("/api/telegraph/42/webhook")
        .header("x-telegram-bot-api-secret-token", "second-fixture")
        .json(payload.clone())
        .await
        .assert_no_content();
    for _ in 0..2 {
        app.post("/api/telegraph/41/webhook")
            .header("x-telegram-bot-api-secret-token", "first-fixture")
            .json(payload.clone())
            .await
            .assert_no_content();
    }
    let cb = json!({"update_id":2,"callback_query":{"id":"cb","from":{"id":123,"is_bot":false,"first_name":"Test"},"inline_message_id":"inline","chat_instance":"instance","data":"action:go;id:42"}});
    app.post("/api/telegraph/42/webhook")
        .header("x-telegram-bot-api-secret-token", "second-fixture")
        .json(cb)
        .await
        .assert_no_content();
    assert_eq!(TelegraphChat::find(51).await?.unwrap().name, "first-handled-handled");
    assert_eq!(TelegraphChat::find(52).await?.unwrap().name, "second-inline");
    let mut fail = payload;
    fail["message"]["text"] = json!("/start fail");
    app.post("/api/telegraph/41/webhook")
        .header("x-telegram-bot-api-secret-token", "first-fixture")
        .json(fail)
        .await
        .assert_status(409);
    Ok(())
}
