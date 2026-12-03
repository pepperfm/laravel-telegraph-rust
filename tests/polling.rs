use laravel_telegraph::{AllowedUpdate, Error, InputFile, OperationError, PreCheckoutQueryId, Telegraph};
use serde_json::json;
use std::time::Duration;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_json, method, path_regex},
};

fn client(server: &MockServer) -> Telegraph {
    Telegraph::from_bot(teloxide_core::Bot::new("123:FIXTURE").set_api_url(server.uri().parse().unwrap()))
}
fn success(result: serde_json::Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({"ok":true,"result":result}))
}
fn info(url: &str) -> serde_json::Value {
    json!({"url":url,"has_custom_certificate":false,"pending_update_count":0})
}
fn msg(id: u32) -> serde_json::Value {
    json!({"update_id":id,"message":{"message_id":7,"date":1700000000,"chat":{"id":123,"type":"private","first_name":"Test"},"text":"hello"}})
}

#[tokio::test]
async fn webhook_lifecycle_and_precheckout_wire_contract() {
    let server = MockServer::start().await;
    let bot = client(&server);
    Mock::given(method("POST"))
        .and(path_regex("(?i)/bot123:FIXTURE/setwebhook$"))
        .and(|r: &wiremock::Request| {
            let b = String::from_utf8_lossy(&r.body);
            for (name, value) in [
                ("url", "https://example.com/hook"),
                ("secret_token", "fixture-secret"),
                ("max_connections", "20"),
                ("allowed_updates", r#"["message","callback_query"]"#),
                ("drop_pending_updates", "false"),
                ("ip_address", "192.0.2.1"),
            ] {
                let marker = format!("name=\"{name}\"");
                let Some(part) = b.split(&marker).nth(1) else {
                    return false;
                };
                if !part.split("\r\n--").next().is_some_and(|p| p.contains(value)) {
                    return false;
                }
            }
            b.contains("filename=\"public.pem\"") && b.contains("public certificate fixture")
        })
        .respond_with(success(json!(true)))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path_regex("(?i)/bot123:FIXTURE/getwebhookinfo$"))
        .respond_with(success(info("https://example.com/hook")))
        .expect(1)
        .mount(&server)
        .await;
    for body in [json!({}), json!({"drop_pending_updates":true})] {
        Mock::given(method("POST"))
            .and(path_regex("(?i)/bot123:FIXTURE/deletewebhook$"))
            .and(body_json(body))
            .respond_with(success(json!(true)))
            .expect(1)
            .mount(&server)
            .await;
    }
    for body in [
        json!({"pre_checkout_query_id":"accept","ok":true}),
        json!({"pre_checkout_query_id":"reject","ok":false,"error_message":"Sold out"}),
    ] {
        Mock::given(method("POST"))
            .and(path_regex("(?i)/bot123:FIXTURE/answerprecheckoutquery$"))
            .and(body_json(body))
            .respond_with(success(json!(true)))
            .expect(1)
            .mount(&server)
            .await;
    }
    assert!(
        bot.set_webhook("http://example.com".parse().unwrap(), "fixture-secret")
            .is_err()
    );
    assert!(
        bot.set_webhook("https://example.com".parse().unwrap(), "invalid secret")
            .is_err()
    );
    assert!(matches!(
        bot.set_webhook("https://example.com".parse().unwrap(), "fixture-secret")
            .unwrap()
            .max_connections(101)
            .send()
            .await,
        Err(OperationError::Invalid(_))
    ));
    assert!(matches!(
        bot.answer_pre_checkout(PreCheckoutQueryId("missing".into()), false)
            .send()
            .await,
        Err(OperationError::Invalid(_))
    ));
    assert!(matches!(
        bot.answer_pre_checkout(PreCheckoutQueryId("bad".into()), true)
            .error_message("bad")
            .send()
            .await,
        Err(OperationError::Invalid(_))
    ));
    assert!(server.received_requests().await.unwrap().is_empty());
    bot.set_webhook("https://example.com/hook".parse().unwrap(), "fixture-secret")
        .unwrap()
        .certificate(InputFile::memory(b"public certificate fixture".to_vec()).file_name("public.pem"))
        .max_connections(20)
        .allowed_updates([AllowedUpdate::Message, AllowedUpdate::CallbackQuery])
        .ip_address("192.0.2.1".parse().unwrap())
        .drop_pending_updates(false)
        .send()
        .await
        .unwrap();
    assert!(bot.webhook_info().send().await.unwrap().url.is_some());
    bot.delete_webhook_request().send().await.unwrap();
    bot.delete_webhook_request()
        .drop_pending_updates(true)
        .send()
        .await
        .unwrap();
    bot.answer_pre_checkout(PreCheckoutQueryId("accept".into()), true)
        .send()
        .await
        .unwrap();
    bot.answer_pre_checkout(PreCheckoutQueryId("reject".into()), false)
        .error_message("Sold out")
        .send()
        .await
        .unwrap();
}
#[tokio::test]
async fn polling_preserves_options_order_and_refuses_active_webhook() {
    let server = MockServer::start().await;
    let bot = client(&server).with_polling_http_timeout(Duration::from_secs(17));
    for r in [
        bot.poll_updates().limit(0),
        bot.poll_updates().limit(101),
        bot.poll_updates().timeout(13),
    ] {
        assert!(matches!(r.send().await, Err(OperationError::Invalid(_))));
    }
    assert!(matches!(
        client(&server).poll_updates().timeout(1).send().await,
        Err(OperationError::Invalid(_))
    ));
    assert!(server.received_requests().await.unwrap().is_empty());
    Mock::given(method("POST"))
        .and(path_regex("(?i)/bot123:FIXTURE/getwebhookinfo$"))
        .respond_with(success(info("https://example.com/hook")))
        .expect(1)
        .mount(&server)
        .await;
    assert!(matches!(
        bot.poll_updates().send().await,
        Err(OperationError::Invalid(_))
    ));
    server.verify().await;
    server.reset().await;
    Mock::given(method("POST"))
        .and(path_regex("(?i)/bot123:FIXTURE/getwebhookinfo$"))
        .respond_with(success(info("")))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path_regex("(?i)/bot123:FIXTURE/getupdates$"))
        .and(body_json(
            json!({"offset":41,"limit":100,"timeout":12,"allowed_updates":["message"]}),
        ))
        .respond_with(success(json!([msg(41), msg(42)])))
        .expect(1)
        .mount(&server)
        .await;
    let updates = bot
        .poll_updates()
        .offset(41)
        .limit(100)
        .timeout(12)
        .allowed_updates([AllowedUpdate::Message])
        .send()
        .await
        .unwrap();
    assert_eq!(updates.iter().map(|u| u.id.0).collect::<Vec<_>>(), [41, 42]);
}
#[tokio::test]
async fn polling_transport_timeout_and_cancellation_are_caller_owned() {
    let server = MockServer::start().await;
    let sdk = teloxide_core::Bot::with_client(
        "123:FIXTURE",
        teloxide_core::net::default_reqwest_settings()
            .timeout(Duration::from_millis(100))
            .build()
            .unwrap(),
    )
    .set_api_url(server.uri().parse().unwrap());
    let bot = Telegraph::from_bot(sdk);
    Mock::given(method("POST"))
        .and(path_regex("(?i)/bot123:FIXTURE/getwebhookinfo$"))
        .respond_with(success(info("")))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path_regex("(?i)/bot123:FIXTURE/getupdates$"))
        .respond_with(success(json!([])).set_delay(Duration::from_millis(350)))
        .mount(&server)
        .await;
    assert!(matches!(
        bot.poll_updates().timeout(0).send().await,
        Err(OperationError::Telegram(Error::Transport))
    ));
    let bot = client(&server);
    let cancel = tokio::time::timeout(Duration::from_millis(30), bot.poll_updates().send()).await;
    assert!(cancel.is_err());
}

#[tokio::test]
async fn polling_recovers_sdk_business_ids_and_retains_unknown_events() {
    use laravel_telegraph::telegram_types::UpdateKind;
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path_regex("(?i)/bot123:FIXTURE/getwebhookinfo$"))
        .respond_with(success(info("")))
        .expect(1)
        .mount(&server)
        .await;
    let deleted = json!({"update_id":41,"deleted_business_messages":{"business_connection_id":"biz",
        "chat":{"id":123,"type":"private","first_name":"Test"},"message_ids":[7,8]}});
    let unknown = json!({"update_id":42,"future_event":{"value":true}});
    Mock::given(method("POST"))
        .and(path_regex("(?i)/bot123:FIXTURE/getupdates$"))
        .respond_with(success(json!([deleted, unknown])))
        .expect(1)
        .mount(&server)
        .await;
    let updates = client(&server).poll_updates().send().await.unwrap();
    let UpdateKind::DeletedBusinessMessages(event) = &updates[0].kind else {
        panic!("Expected native deleted business messages");
    };
    assert_eq!(event.message_ids.iter().map(|id| id.0).collect::<Vec<_>>(), [7, 8]);
    assert!(matches!(&updates[1].kind,UpdateKind::Error(raw) if raw==&unknown));
}

#[tokio::test]
async fn malformed_sdk_poll_response_is_contained_without_retry() {
    for payload in [
        json!({"update_id":41,"poll_answer":{"poll_id":"p","option_ids":[0]}}),
        json!({"update_id":41,"message_reaction":{"chat":{"id":123,"type":"private","first_name":"T"},"message_id":1,"date":1700000000,"old_reaction":[],"new_reaction":[]}}),
    ] {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path_regex("(?i)/bot123:FIXTURE/getwebhookinfo$"))
            .respond_with(success(info("")))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path_regex("(?i)/bot123:FIXTURE/getupdates$"))
            .respond_with(success(json!([payload])))
            .expect(1)
            .mount(&server)
            .await;
        assert!(matches!(
            client(&server).poll_updates().send().await,
            Err(OperationError::Telegram(Error::InvalidResponse))
        ));
        server.verify().await;
    }
}

#[tokio::test]
async fn polling_rejects_batch_with_undecodable_known_event() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path_regex("(?i)/bot123:FIXTURE/getwebhookinfo$"))
        .respond_with(success(info("")))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path_regex("(?i)/bot123:FIXTURE/getupdates$"))
        .and(body_json(json!({"offset":41})))
        .respond_with(success(json!([msg(41),{"update_id":42,"message":{}},msg(43)])))
        .expect(1)
        .mount(&server)
        .await;
    assert!(matches!(
        client(&server).poll_updates().offset(41).send().await,
        Err(OperationError::Telegram(Error::InvalidResponse))
    ));
    server.verify().await;
}
