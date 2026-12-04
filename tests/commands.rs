use laravel::testing::prelude::*;
use laravel_telegraph::{TelegraphConfig, TelegraphServiceProvider};

laravel::db::migrations!(fn native_queue_migrations = "tests/fixtures/native_queue_migrations");

fn without_commands() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(TelegraphServiceProvider::new());
        })
        .create()
}

#[laravel::test(app = without_commands)]
async fn package_commands_are_opt_in(app: Application) {
    app.command("list")
        .await
        .assert_successful()
        .assert_output_missing("telegraph:bot:create");
}

fn with_commands() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(TelegraphServiceProvider::new().with_commands());
        })
        .create()
}

#[laravel::test(app = with_commands)]
async fn command_listing_and_unattended_credentials(app: Application) {
    let result = app.command("list").await;
    result.assert_successful();
    for name in [
        "telegraph:bot:create",
        "telegraph:chat:create",
        "telegraph:webhook:register",
        "telegraph:webhook:unregister",
        "telegraph:webhook:info",
    ] {
        result.assert_output_contains(name);
    }
    app.command("telegraph:bot:create --no-interaction")
        .await
        .assert_failed();
    app.command("telegraph:bot:create --help")
        .await
        .assert_successful()
        .assert_output_missing("--token");
    app.command("telegraph:chat:create 0 -123 Fixture")
        .await
        .assert_failed();
}

#[tokio::test]
async fn invalid_trusted_api_endpoints_are_rejected_at_boot() {
    for endpoint in [
        "file:///tmp/fixture",
        "data:text/plain,fixture",
        "https://user@example.com",
        "https://example.com/?x=1",
        "https://example.com/#fragment",
    ] {
        let endpoint = url::Url::parse(endpoint).unwrap();
        let app = Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_providers(|providers| {
                providers.add(TelegraphServiceProvider::new());
            })
            .with_config(move |config, _| {
                config.section_mut::<TelegraphConfig>().api_url = Some(endpoint);
            })
            .create();
        assert!(app.boot().await.is_err());
    }
}

#[tokio::test]
#[ignore = "requires an explicitly isolated PostgreSQL database"]
async fn console_crud_and_webhook_lifecycle() -> laravel::Result<()> {
    use laravel_telegraph::{ChatId, TelegraphBot};
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{body_json, body_string_contains, header, method, path_regex},
    };

    let database = std::env::var("TELEGRAPH_TEST_DATABASE_URL").expect("isolated PostgreSQL URL");
    let server = MockServer::start().await;
    let redirected = MockServer::start().await;
    let endpoint = server.uri().parse().unwrap();
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("DB_CONNECTION", "pgsql")
        .with_env("DATABASE_URL", database)
        .with_migrations(native_queue_migrations())
        .with_providers(|providers| {
            providers.add(TelegraphServiceProvider::new().with_commands());
        })
        .with_config(move |config, _| {
            let config = config.section_mut::<TelegraphConfig>();
            config.install_migrations = true;
            config.api_url = Some(endpoint);
            config.set_webhook_secret(1, "fixture-hook");
            config.default_parse_mode = None;
            config.configure_http_client(|builder| {
                builder
                    .user_agent("telegraph-fixture")
                    .referer(true)
                    .redirect(reqwest::redirect::Policy::limited(5))
                    .retry(
                        reqwest::retry::for_host("127.0.0.1")
                            .no_budget()
                            .max_retries_per_request(1)
                            .classify_fn(|result| {
                                if result.status() == Some(reqwest::StatusCode::BAD_GATEWAY) {
                                    result.retryable()
                                } else {
                                    result.success()
                                }
                            }),
                    )
            });
        })
        .create();
    app.boot().await?;
    app.command("migrate --force").await.assert_successful();
    app.command("migrate --force").await.assert_successful();
    app.scope(async || {
        let migration_count = laravel::db::query!("SELECT count(*) FROM migrations")
            .scalar::<i64>().await?;
        assert_eq!(migration_count, Some(2));
        let queue_index = laravel::db::query!(
            "SELECT count(*) FROM pg_indexes WHERE schemaname = 'public' AND tablename = 'jobs' AND indexdef LIKE '%(queue, id)%'"
        ).scalar::<i64>().await?;
        assert_eq!(queue_index, Some(1));
        Ok::<_, laravel::Error>(())
    }).await?;
    let result = app
        .command("telegraph:bot:create --name Fixture")
        .expects_password("Telegram bot credential", "123:FIXTURE")
        .await;
    result
        .assert_successful()
        .assert_output_contains("Registered bot row 1")
        .assert_output_missing("123:FIXTURE")
        .assert_error_output_missing("123:FIXTURE");
    app.command("telegraph:bot:create")
        .expects_password("Telegram bot credential", "123:SECOND")
        .await
        .assert_failed()
        .assert_error_output_missing("123:SECOND");
    app.command("telegraph:chat:create 1 -100123 Channel --chat-type channel")
        .await
        .assert_successful()
        .assert_output_contains("Registered chat row");
    app.command("telegraph:chat:create 1 -100123 Duplicate")
        .await
        .assert_failed();
    app.command("telegraph:chat:create 999 -100123 Missing")
        .await
        .assert_failed();
    app.scope(async || {
        let bot = TelegraphBot::find_by_telegram_id(123).await?.unwrap();
        let chat = bot.find_chat(ChatId(-100123)).await?.unwrap();
        assert_eq!(chat.name, "Channel");
        assert_eq!(chat.chat_type.as_deref(), Some("channel"));
        Ok::<_, laravel::Error>(())
    })
    .await?;
    app.command("telegraph:webhook:register 1 https://example.com/api/telegraph/1/webhook")
        .expects_confirmation(
            "Register or replace webhook for bot row 1 at https://example.com (path hidden)?",
            false,
        )
        .await
        .assert_failed();
    app.command("telegraph:webhook:unregister 1")
        .expects_confirmation("Remove webhook for bot row 1?", false)
        .await
        .assert_failed();
    app.command("telegraph:webhook:register 1 http://example.com/webhook --force")
        .await
        .assert_failed();
    assert!(server.received_requests().await.unwrap().is_empty());
    Mock::given(method("POST"))
        .and(path_regex("(?i)/setwebhook$"))
        .and(header("user-agent", "telegraph-fixture"))
        .and(body_string_contains("https://example.com/api/telegraph/1/webhook"))
        .and(body_string_contains("fixture-hook"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok":true,"result":true})))
        .expect(1)
        .mount(&server)
        .await;
    app.command("telegraph:webhook:register 1 https://example.com/api/telegraph/1/webhook --force")
        .await
        .assert_successful()
        .assert_error_output_missing("fixture-hook");
    Mock::given(method("POST")).and(path_regex("(?i)/getwebhookinfo$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok":true,"result":{"url":"https://example.com/hidden","has_custom_certificate":false,"pending_update_count":7,"last_error_message":"private-detail"}}))).expect(1).mount(&server).await;
    app.command("telegraph:webhook:info 1")
        .await
        .assert_successful()
        .assert_output_contains("Pending updates: 7")
        .assert_output_missing("private-detail")
        .assert_output_missing("https://example.com/hidden");
    Mock::given(method("POST"))
        .and(path_regex("(?i)/deletewebhook$"))
        .and(body_json(json!({"drop_pending_updates":false})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok":true,"result":true})))
        .expect(1)
        .mount(&server)
        .await;
    app.command("telegraph:webhook:unregister 1")
        .expects_confirmation("Remove webhook for bot row 1?", true)
        .await
        .assert_successful();
    Mock::given(method("POST"))
        .and(path_regex("(?i)/sendmessage$"))
        .and(header("user-agent", "telegraph-fixture"))
        .and(body_json(json!({"chat_id":-100123,"text":"fixture"})))
        .respond_with(ResponseTemplate::new(302).insert_header("location", redirected.uri()))
        .expect(1)
        .mount(&server)
        .await;
    app.scope(async || {
        let bot = TelegraphBot::find_by_telegram_id(123).await?.unwrap();
        let result = bot
            .client()
            .await?
            .chat(ChatId(-100123))
            .message("fixture")
            .send()
            .await;
        assert!(matches!(result, Err(laravel_telegraph::Error::Transport)));
        Ok::<_, laravel::Error>(())
    })
    .await?;
    assert!(redirected.received_requests().await.unwrap().is_empty());
    Mock::given(method("POST"))
        .and(path_regex("(?i)/sendmessage$"))
        .and(body_json(json!({"chat_id":-100123,"text":"retry-probe"})))
        .respond_with(ResponseTemplate::new(502).set_body_string("fixture bad gateway"))
        .expect(1)
        .mount(&server)
        .await;
    app.scope(async || {
        let bot = TelegraphBot::find_by_telegram_id(123).await?.unwrap();
        let result = bot
            .client()
            .await?
            .chat(ChatId(-100123))
            .message("retry-probe")
            .send()
            .await;
        assert!(matches!(
            result,
            Err(laravel_telegraph::Error::InvalidResponse | laravel_telegraph::Error::Transport)
        ));
        Ok::<_, laravel::Error>(())
    })
    .await?;
    Mock::given(method("POST"))
        .and(path_regex("(?i)/sendmessage$"))
        .and(body_json(json!({"chat_id":-100123,"text":"native-queue"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "ok":true,"result":{"message_id":44,"date":1700000000,
            "chat":{"id":-100123,"type":"channel","title":"Channel"},"text":"native-queue"}
        })))
        .expect(1)
        .mount(&server)
        .await;
    app.scope(async || {
        use laravel_telegraph::{TelegraphMessage, TelegraphRoute};
        let route = TelegraphRoute::DirectChat {
            bot_id: 1,
            chat_id: -100123,
        };
        laravel::notification::to(&route)
            .queue(TelegraphMessage::new("native-queue"))
            .await?;
        Ok::<_, laravel::Error>(())
    })
    .await?;
    app.command("queue:work database --queue=default --stop-when-empty --sleep=0")
        .await
        .assert_successful();
    app.scope(async || {
        let count = laravel::db::query!("SELECT count(*) FROM jobs").scalar::<i64>().await?;
        assert_eq!(count, Some(0));
        let failures = laravel::db::query!("SELECT count(*) FROM failed_jobs")
            .scalar::<i64>()
            .await?;
        assert_eq!(failures, Some(0));
        Ok::<_, laravel::Error>(())
    })
    .await?;
    server.verify().await;
    Ok(())
}
