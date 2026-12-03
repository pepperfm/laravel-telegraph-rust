use laravel_telegraph::{ChatId, Error, Telegraph};
use serde_json::json;
use teloxide_core::Bot;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_json, method, path_regex},
};

fn client(server: &MockServer) -> Telegraph {
    Telegraph::from_bot(Bot::new("123:TEST").set_api_url(server.uri().parse().unwrap()))
}

fn message_response() -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({
        "ok": true,
        "result": {"message_id": 42, "date": 1700000000, "chat": {"id": 123, "type": "private", "first_name": "Test"}, "text": "test"}
    }))
}

#[tokio::test]
async fn sends_html_with_reply_and_keyboard_removal() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path_regex("(?i)/bot123:TEST/sendmessage$"))
        .and(body_json(json!({
            "chat_id": 123, "text": "<b>test</b>", "parse_mode": "HTML",
            "reply_parameters": {"message_id": 7},
            "reply_markup": {"remove_keyboard": true}
        })))
        .respond_with(message_response())
        .expect(1)
        .mount(&server)
        .await;

    let response = client(&server)
        .chat(ChatId(123))
        .html("<b>test</b>")
        .reply_to(laravel_telegraph::MessageId(7))
        .remove_reply_keyboard()
        .send()
        .await
        .unwrap();
    assert_eq!(response.id.0, 42);
}

#[tokio::test]
async fn bot_menu_and_chat_menu_are_distinct() {
    let server = MockServer::start().await;
    let url = "https://example.com/app";
    let button = json!({"type": "web_app", "text": "Open", "web_app": {"url": url}});
    for payload in [
        json!({"menu_button": button}),
        json!({"chat_id": 123, "menu_button": button}),
    ] {
        Mock::given(method("POST"))
            .and(path_regex("(?i)/bot123:TEST/setchatmenubutton$"))
            .and(body_json(payload))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok": true, "result": true})))
            .expect(1)
            .mount(&server)
            .await;
    }
    let telegraph = client(&server);
    telegraph
        .set_menu_button()
        .web_app("Open", url.parse().unwrap())
        .await
        .unwrap();
    telegraph
        .chat(ChatId(123))
        .set_menu_button()
        .web_app("Open", url.parse().unwrap())
        .await
        .unwrap();
}

#[tokio::test]
async fn telegram_rejection_is_not_success() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(400).set_body_json(json!({
            "ok": false, "error_code": 400, "description": "Bad Request: chat not found"
        })))
        .mount(&server)
        .await;
    let result = client(&server).chat(ChatId(123)).message("test").send().await;
    assert!(matches!(result, Err(Error::Rejected(_))));
}

#[tokio::test]
async fn webhook_requires_secret() {
    let server = MockServer::start().await;
    let telegraph = client(&server);
    let url = "https://example.com/telegram/webhook";
    assert!(matches!(
        telegraph.register_webhook(url.parse().unwrap(), "").await,
        Err(Error::InvalidSecret)
    ));
    Mock::given(method("POST"))
        .and(path_regex("(?i)/bot123:TEST/setwebhook$"))
        .and(move |request: &wiremock::Request| {
            let body = String::from_utf8_lossy(&request.body);
            body.contains("name=\"url\"")
                && body.contains(url)
                && body.contains("name=\"secret_token\"")
                && body.contains("test-secret")
        })
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok": true, "result": true})))
        .expect(1)
        .mount(&server)
        .await;
    telegraph
        .register_webhook(url.parse().unwrap(), "test-secret")
        .await
        .unwrap();
}

#[tokio::test]
async fn photo_uses_caption_and_html_in_multipart_request() {
    use laravel_telegraph::InputFile;
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path_regex("(?i)/bot123:TEST/sendphoto$"))
        .and(|r: &wiremock::Request| {
            let body = String::from_utf8_lossy(&r.body);
            body.contains("name=\"caption\"")
                && body.contains("<b>test</b>")
                && body.contains("name=\"photo\"")
                && body.contains("https://example.com/photo.jpg")
                && body.contains("name=\"parse_mode\"")
                && body.contains("HTML")
        })
        .respond_with(message_response())
        .expect(1)
        .mount(&server)
        .await;
    let response = client(&server)
        .chat(ChatId(123))
        .html("<b>test</b>")
        .photo(InputFile::url("https://example.com/photo.jpg".parse().unwrap()))
        .send()
        .await
        .unwrap();
    assert_eq!(response.id.0, 42);
}

#[tokio::test]
async fn document_upload_keeps_filename_and_contents() {
    use laravel_telegraph::InputFile;
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path_regex("(?i)/bot123:TEST/senddocument$"))
        .and(|r: &wiremock::Request| {
            let body = String::from_utf8_lossy(&r.body);
            body.contains("filename=\"incident.txt\"")
                && body.contains("fixture diagnostic report")
                && body.contains("name=\"document\"")
        })
        .respond_with(message_response())
        .expect(1)
        .mount(&server)
        .await;
    let document = InputFile::memory(b"fixture diagnostic report".to_vec()).file_name("incident.txt");
    client(&server).chat(ChatId(123)).document(document).await.unwrap();
}

#[tokio::test]
async fn rate_limit_retains_retry_after_and_does_not_retry() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(429).set_body_json(json!({
            "ok": false, "error_code": 429, "description": "Too Many Requests: retry after 120",
            "parameters": {"retry_after": 120}
        })))
        .expect(1)
        .mount(&server)
        .await;
    assert!(matches!(
        client(&server).chat(ChatId(123)).message("test").send().await,
        Err(Error::RateLimited(120))
    ));
}

#[tokio::test]
async fn malformed_response_is_ambiguous_and_does_not_retry() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(502).set_body_string("broken upstream"))
        .expect(1)
        .mount(&server)
        .await;
    assert!(matches!(
        client(&server).chat(ChatId(123)).message("test").send().await,
        Err(Error::InvalidResponse | Error::Transport)
    ));
}

#[tokio::test]
async fn connection_failure_does_not_expose_bot_token() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    drop(listener);
    let telegraph = Telegraph::from_bot(Bot::new("123:TEST").set_api_url(format!("http://{address}").parse().unwrap()));
    let error = telegraph.chat(ChatId(123)).message("test").send().await.unwrap_err();
    assert!(matches!(error, Error::Transport), "unexpected error: {error:?}");
    assert!(!format!("{error:?} {error}").contains("123:TEST"));
}

#[tokio::test]
async fn chat_actions_deletion_and_webhook_removal() {
    use laravel_telegraph::{ChatAction, MessageId};
    let server = MockServer::start().await;
    for (api_method, payload) in [
        ("sendchataction", json!({"chat_id":123,"action":"typing"})),
        ("deletemessage", json!({"chat_id":123,"message_id":42})),
        ("deletewebhook", json!({})),
    ] {
        Mock::given(method("POST"))
            .and(path_regex(format!("(?i)/bot123:TEST/{api_method}$")))
            .and(body_json(payload))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok":true,"result":true})))
            .expect(1)
            .mount(&server)
            .await;
    }
    let telegraph = client(&server);
    let chat = telegraph.chat(ChatId(123));
    chat.chat_action(ChatAction::Typing).await.unwrap();
    chat.delete_message(MessageId(42)).await.unwrap();
    telegraph.delete_webhook().await.unwrap();
}

#[tokio::test]
async fn sticker_uses_existing_telegram_file_id() {
    use laravel_telegraph::{FileId, InputFile};
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path_regex("(?i)/bot123:TEST/sendsticker$"))
        .and(|r: &wiremock::Request| {
            let body = String::from_utf8_lossy(&r.body);
            body.contains("name=\"sticker\"") && body.contains("fixture-file-id")
        })
        .respond_with(message_response())
        .expect(1)
        .mount(&server)
        .await;
    let message = client(&server)
        .chat(ChatId(123))
        .sticker(InputFile::file_id(FileId("fixture-file-id".into())))
        .await
        .unwrap();
    assert_eq!(message.id.0, 42);
}

#[tokio::test]
async fn markdown_and_plain_text_keep_their_parse_modes() {
    let server = MockServer::start().await;
    for payload in [
        json!({"chat_id":123,"text":"*hello*","parse_mode":"Markdown"}),
        json!({"chat_id":123,"text":"<literal>"}),
    ] {
        Mock::given(method("POST"))
            .and(path_regex("(?i)/bot123:TEST/sendmessage$"))
            .and(body_json(payload))
            .respond_with(message_response())
            .expect(1)
            .mount(&server)
            .await;
    }
    let telegraph = client(&server);
    telegraph.chat(ChatId(123)).markdown("*hello*").send().await.unwrap();
    telegraph
        .default_parse_mode(None)
        .chat(ChatId(123))
        .message("<literal>")
        .send()
        .await
        .unwrap();
}

#[tokio::test]
async fn provider_error_text_is_not_leaked() {
    let server = MockServer::start().await;
    for (text, description) in [
        ("unknown", "Unexpected fixture-private-value"),
        ("entities", "Bad Request: can't parse entities: fixture-private-value"),
    ] {
        Mock::given(method("POST"))
            .and(path_regex("(?i)/bot123:TEST/sendmessage$"))
            .and(body_json(json!({"chat_id":123,"text":text,"parse_mode":"HTML"})))
            .respond_with(ResponseTemplate::new(400).set_body_json(json!({
                "ok":false,"error_code":400,"description":description
            })))
            .expect(1)
            .mount(&server)
            .await;
        let error = client(&server)
            .chat(ChatId(123))
            .message(text)
            .send()
            .await
            .unwrap_err();
        assert!(matches!(error, Error::Rejected(_)));
        assert!(!format!("{error} {error:?}").contains("fixture-private-value"));
    }
}
