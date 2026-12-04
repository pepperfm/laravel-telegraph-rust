use laravel::{db, notification, notification::Receives, testing::prelude::*};
use laravel_telegraph::{
    TelegraphBot, TelegraphChannel, TelegraphChat, TelegraphConfig, TelegraphMessage, TelegraphRoute,
    TelegraphServiceProvider,
};
use std::sync::{Arc, Mutex};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_json, method, path_regex},
};

struct Recipient(TelegraphRoute);
impl Receives<TelegraphChannel> for Recipient {
    fn route(&self) -> Option<TelegraphRoute> {
        Some(self.0)
    }
}
struct Alert(&'static str);
#[notification]
impl Alert {
    #[via(TelegraphChannel)]
    fn telegram(&self, _: &Recipient) -> TelegraphMessage {
        TelegraphMessage::new(self.0)
    }
}

async fn schema_snapshot() -> laravel::Result<Vec<String>> {
    db::query!(
        "SELECT concat_ws('|', 'column', table_name, column_name, udt_name, is_nullable, column_default) AS definition
         FROM information_schema.columns WHERE table_schema = 'public' AND table_name <> 'migrations'
         UNION ALL
         SELECT concat_ws('|', 'index', tablename, indexname, indexdef)
         FROM pg_indexes WHERE schemaname = 'public' AND tablename <> 'migrations'
         ORDER BY 1"
    )
    .select_as::<String>()
    .await
}

#[tokio::test]
#[ignore = "requires an isolated empty PostgreSQL database"]
async fn existing_sp_schema_webhook_and_real_queue() -> laravel::Result<()> {
    let url = std::env::var("TELEGRAPH_TEST_DATABASE_URL").expect("isolated PostgreSQL URL");
    let driver = std::env::var("TELEGRAPH_TEST_QUEUE_DRIVER").unwrap_or_else(|_| "database".into());
    assert!(matches!(driver.as_str(), "database" | "redis"));
    let server = MockServer::start().await;
    let endpoint = server.uri().parse().unwrap();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let recorded = seen.clone();
    let builder = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("DB_CONNECTION", "pgsql")
        .with_env("DATABASE_URL", url)
        .with_env("QUEUE_CONNECTION", driver.clone())
        .with_env("DB_STICKY", "false")
        .with_providers(|providers| {
            providers.add(TelegraphServiceProvider::new().with_webhook(move |ctx| {
                let recorded = recorded.clone();
                async move {
                    let chat = ctx.chat().map(|chat| chat.id.0);
                    let command = ctx
                        .command("sp_bot")
                        .map(|c| (c.name.to_owned(), c.arguments.to_owned()));
                    recorded.lock().unwrap().push((ctx.bot.id, chat, command));
                    Ok(())
                }
            }));
        })
        .with_config(move |config, _| {
            let config = config.section_mut::<TelegraphConfig>();
            config.api_url = Some(endpoint);
            config.set_webhook_secret(41, "secret-41");
            config.set_webhook_secret(43, "secret-43");
        });
    let builder = if driver == "redis" {
        builder.with_env(
            "REDIS_URL",
            std::env::var("TELEGRAPH_TEST_REDIS_URL").expect("isolated Redis URL"),
        )
    } else {
        builder
    };
    let app = builder.create();
    app.boot().await?;
    let schema = app.scope(async || {
        let tables = db::query!("SELECT count(*) FROM information_schema.tables WHERE table_schema = 'public'")
            .scalar::<i64>().await?;
        assert_eq!(tables, Some(0), "fixture requires an empty disposable database");
        for statement in include_str!("fixtures/sp_schema.sql").split(';').map(str::trim).filter(|s| !s.is_empty()) {
            db::default_connection()?.query(statement).statement().await?;
        }
        let schema = schema_snapshot().await?;
        db::query!("INSERT INTO telegraph_bots (id, token, name) VALUES (41, '123:OLD', 'SP'), (43, '456:OTHER', 'Other')").statement().await?;
        db::query!("INSERT INTO telegraph_chats (id, chat_id, name, type, from_user, telegraph_bot_id) VALUES (42, '-100123', 'original', 'channel', '{{\"id\":123}}'::jsonb, 41)").statement().await?;
        db::query!("INSERT INTO users (id, telegraph_chat_id) VALUES ('00000000-0000-0000-0000-000000000001', 42)").statement().await?;
        let registered = TelegraphBot::register("789:FIXTURE", Some("New bot")).await?;
        assert_eq!(registered.name.as_deref(), Some("New bot"));
        assert!(!format!("{registered:?}").contains("789:FIXTURE"));
        assert!(serde_json::to_value(&registered).unwrap().get("token").is_none());
        assert!(registered.created_at.is_some());
        let duplicate = TelegraphBot::register("789:FIXTURE", None).await.unwrap_err();
        assert!(!format!("{duplicate} {duplicate:?}").contains("789:FIXTURE"));
        assert!(TelegraphBot::register("invalid", None).await.is_err());
        let chat = TelegraphChat::find(42).await?.unwrap();
        assert_eq!(chat.chat_id, "-100123");
        assert_eq!(TelegraphChat::find_by_telegram_id(41, laravel_telegraph::ChatId(-100123)).await?.unwrap().id, 42);
        assert!(TelegraphChat::find_by_telegram_id(43, laravel_telegraph::ChatId(-100123)).await?.is_none());
        assert_eq!(TelegraphBot::find_by_telegram_id(123).await?.unwrap().id, 41);
        assert!(chat.created_at.is_none());

        assert_eq!(chat.chat_type.as_deref(), Some("channel"));
        assert_eq!(chat.from_user.unwrap()["id"], 123);
        assert!(TelegraphBot::find(41).await?.is_some());
        Ok::<_, laravel::Error>(schema)
    }).await?;
    // The existing application schema must not run the opt-in package migration.
    app.command("migrate --force").await.assert_successful();

    let user = json!({"id":123,"is_bot":false,"first_name":"Test","username":"tester"});
    let private = json!({"id":123,"type":"private","first_name":"Test"});
    let channel = json!({"id":-100123,"type":"channel","title":"Channel"});
    let message = |chat: serde_json::Value, text: &str| json!({"message_id":7,"date":1700000000,"chat":chat,"from":user,"text":text});
    let updates = [
        json!({"update_id":1,"message":message(private.clone(),"/start")}),
        json!({"update_id":2,"message":message(private.clone(),"/release@sp_bot 2.7.0 release notes")}),
        json!({"update_id":3,"message":message(private.clone(),"/start@other_bot")}),
        json!({"update_id":4,"message":message(json!({"id":999,"type":"private","first_name":"Unknown"}),"hello")}),
        json!({"update_id":5,"callback_query":{"id":"cb","from":user,"chat_instance":"instance","message":message(private.clone(),"hello"),"data":"test"}}),
        json!({"update_id":6,"channel_post":message(channel.clone(),"tester")}),
        json!({"update_id":7,"edited_channel_post":message(channel.clone(),"/release")}),
        json!({"update_id":8,"my_chat_member":{"chat":channel,"from":user,"date":1700000000,"old_chat_member":{"user":{"id":42,"is_bot":true,"first_name":"Bot"},"status":"left"},"new_chat_member":{"user":{"id":42,"is_bot":true,"first_name":"Bot"},"status":"member"}}}),
    ];
    for payload in updates {
        app.post("/api/telegraph/41/webhook")
            .header("x-telegram-bot-api-secret-token", "secret-41")
            .json(payload)
            .await
            .assert_no_content();
    }
    app.post("/api/telegraph/41/webhook")
        .header("x-telegram-bot-api-secret-token", "secret-43")
        .json(json!({"update_id":9,"message":message(private,"/start")}))
        .await
        .assert_status(404);
    {
        let seen = seen.lock().unwrap();
        assert_eq!(seen.len(), 8);
        assert_eq!(seen[0], (41, Some(123), Some(("start".into(), "".into()))));
        assert_eq!(seen[1].2, Some(("release".into(), "2.7.0 release notes".into())));
        assert_eq!(seen[2].2, None);
        assert_eq!(seen[3].1, Some(999));
        assert_eq!(seen[4].1, Some(123));
        for record in &seen[5..] {
            assert_eq!(record.1, Some(-100123));
            assert_eq!(record.2, None);
        }
    }

    for (text, response) in [
        ("ok", ResponseTemplate::new(200).set_body_json(json!({"ok":true,"result":{"message_id":42,"date":1700000000,"chat":{"id":-100123,"type":"channel","title":"Channel"},"text":"ok"}}))),
        ("ambiguous", ResponseTemplate::new(502).set_body_string("broken")),
        ("rejected", ResponseTemplate::new(400).set_body_json(json!({"ok":false,"error_code":400,"description":"Bad Request: chat not found"}))),
    ] {
        Mock::given(method("POST")).and(path_regex("(?i)/bot123:NEW/sendmessage$"))
            .and(body_json(json!({"chat_id":-100123,"text":text,"parse_mode":"HTML"})))
            .respond_with(response).expect(1).mount(&server).await;
    }
    Mock::given(method("POST"))
        .and(path_regex("(?i)/bot456:OTHER/sendmessage$"))
        .and(body_json(json!({"chat_id":42,"text":"admin","parse_mode":"HTML"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "ok":true,"result":{"message_id":43,"date":1700000000,
            "chat":{"id":42,"type":"private","first_name":"Admin"},"text":"admin"}
        })))
        .expect(2)
        .mount(&server)
        .await;
    app.scope(async || {
        let route = TelegraphRoute::StoredChat { row_id: 42 };
        notification::to(&Recipient(route)).queue(Alert("ok")).await?;
        for text in ["ambiguous", "rejected"] {
            notification::to(&route).queue(TelegraphMessage::new(text)).await?;
        }
        let direct = TelegraphRoute::DirectChat {
            bot_id: 43,
            chat_id: 42,
        };
        notification::to(&direct).queue(TelegraphMessage::new("admin")).await?;
        let missing = TelegraphRoute::DirectChat {
            bot_id: 9999,
            chat_id: 42,
        };
        let failure = notification::to(&missing)
            .send(TelegraphMessage::new("missing"))
            .await
            .unwrap_err();
        assert!(laravel_queue::queue::delivery::refused(&failure));
        notification::to(&missing)
            .queue(TelegraphMessage::new("missing"))
            .await?;
        let stale = TelegraphChat::register(41, laravel_telegraph::ChatId(-100456), "Stale", None, None).await?;
        notification::to(&TelegraphRoute::StoredChat { row_id: stale.id })
            .queue(TelegraphMessage::new("stale"))
            .await?;
        let payloads = if driver == "redis" {
            laravel::redis::hgetall("queues:{default}:payloads")
                .await?
                .into_values()
                .collect::<Vec<_>>()
        } else {
            db::query!("SELECT payload FROM jobs").select_as::<String>().await?
        };
        assert_eq!(payloads.len(), 6);
        for payload in payloads {
            assert!(payload.contains("telegraph"));
            assert!(!payload.contains("123:OLD") && !payload.contains("123:NEW") && !payload.contains("456:OTHER"));
        }
        let stale_id = stale.id;
        db::query!("DELETE FROM telegraph_chats WHERE id = {stale_id}")
            .statement()
            .await?;
        TelegraphBot::find(41).await?.unwrap().rotate_token("123:NEW").await?;
        Ok::<_, laravel::Error>(())
    })
    .await?;
    app.command(&format!(
        "queue:work {driver} --queue=default --stop-when-empty --sleep=0"
    ))
    .await
    .assert_successful();
    app.scope(async || {
        assert_eq!(db::query!("SELECT count(*) FROM jobs").scalar::<i64>().await?, Some(0));
        if driver == "redis" {
            assert!(laravel::redis::hgetall("queues:{default}:payloads").await?.is_empty());
        }
        let failures = db::query!("SELECT error FROM failed_jobs")
            .select_as::<String>()
            .await?;
        assert_eq!(failures.len(), 4);
        for expected in [
            "Invalid Telegram response; delivery outcome is unknown",
            "Telegram rejected the request:",
            "Telegraph notification bot no longer exists",
            "Telegraph notification chat no longer exists",
        ] {
            assert_eq!(
                failures.iter().filter(|error| error.contains(expected)).count(),
                1,
                "Missing or duplicate failure category: {expected}"
            );
        }
        let failed_payloads = db::query!("SELECT payload FROM failed_jobs")
            .select_as::<String>()
            .await?;
        for payload in failed_payloads.iter().chain(&failures) {
            assert!(!payload.contains("123:OLD") && !payload.contains("123:NEW") && !payload.contains("456:OTHER"));
        }
        assert_eq!(
            db::query!("SELECT count(*) FROM users WHERE telegraph_chat_id = 42")
                .scalar::<i64>()
                .await?,
            Some(1)
        );
        assert_eq!(
            db::query!("SELECT count(*) FROM telegraph_chats")
                .scalar::<i64>()
                .await?,
            Some(1)
        );
        notification::to(&TelegraphRoute::DirectChat {
            bot_id: 43,
            chat_id: 42,
        })
        .send(TelegraphMessage::new("admin"))
        .await?;
        assert_eq!(schema_snapshot().await?, schema);
        Ok::<_, laravel::Error>(())
    })
    .await?;
    server.verify().await;
    Ok(())
}
