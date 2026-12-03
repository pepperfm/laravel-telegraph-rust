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
