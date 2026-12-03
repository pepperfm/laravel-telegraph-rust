use laravel_telegraph::*;
use serde_json::json;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_json, method, path_regex},
};
fn client(server: &MockServer) -> Telegraph {
    Telegraph::from_bot(teloxide_core::Bot::new("123:FIXTURE").set_api_url(server.uri().parse().unwrap()))
}
fn msg() -> serde_json::Value {
    json!({"message_id":42,"date":1700000000,"chat":{"id":123,"type":"private","first_name":"Test"}})
}

#[tokio::test]
async fn keyboard_markup_send_edit_clear_and_callback_wire_contract() {
    let server = MockServer::start().await;
    let kb = Keyboard::new()
        .row([Button::action("Go", "go").unwrap()])
        .unwrap()
        .build()
        .unwrap();
    let inline = json!({"inline_keyboard":[[{"text":"Go","callback_data":"action:go"}]]});
    for (endpoint, body, result) in [
        (
            "sendMessage",
            json!({"chat_id":123,"text":"click","parse_mode":"HTML","reply_markup":inline}),
            msg(),
        ),
        (
            "sendMessage",
            json!({"chat_id":123,"text":"reply","parse_mode":"HTML","reply_markup":{"force_reply":true,"input_field_placeholder":"Answer","selective":true}}),
            msg(),
        ),
        (
            "editMessageReplyMarkup",
            json!({"chat_id":123,"message_id":7,"business_connection_id":"biz","reply_markup":inline}),
            msg(),
        ),
        (
            "editMessageReplyMarkup",
            json!({"inline_message_id":"inline-id","reply_markup":{"inline_keyboard":[]}}),
            json!(true),
        ),
        (
            "answerCallbackQuery",
            json!({"callback_query_id":"callback-id","text":"Done","show_alert":true,"cache_time":5}),
            json!(true),
        ),
        ("sendDice", json!({"chat_id":123,"reply_markup":inline}), msg()),
    ] {
        Mock::given(method("POST"))
            .and(path_regex(format!("(?i)/bot123:FIXTURE/{endpoint}$")))
            .and(body_json(body))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok":true,"result":result})))
            .expect(1)
            .mount(&server)
            .await;
    }
    let bot = client(&server);
    let chat = bot.chat(ChatId(123));
    chat.message("click")
        .remove_reply_keyboard()
        .reply_markup(kb.clone())
        .send()
        .await
        .unwrap();
    chat.text("reply")
        .reply_markup(
            ForceReply::new()
                .input_field_placeholder(Some("Answer".into()))
                .selective(),
        )
        .send()
        .await
        .unwrap();
    chat.in_business(BusinessConnectionId("biz".into()))
        .replace_keyboard(MessageId(7), kb.clone())
        .unwrap()
        .send()
        .await
        .unwrap();
    let _: True = bot.inline_message("inline-id").delete_keyboard().send().await.unwrap();
    bot.answer_callback(CallbackQueryId("callback-id".into()))
        .text("Done")
        .show_alert(true)
        .cache_time(5)
        .send()
        .await
        .unwrap();
    chat.dice().reply_markup(kb).send().await.unwrap();
}

#[tokio::test]
async fn invalid_markup_never_reaches_transport() {
    let server = MockServer::start().await;
    let chat = client(&server).chat(ChatId(123));
    let biz = chat.in_business(BusinessConnectionId("biz".into()));
    let reply = ReplyKeyboard::new()
        .row([ReplyButton::text("No").unwrap()])
        .unwrap()
        .build()
        .unwrap();
    let web = Keyboard::new()
        .row([Button::web_app("App", "https://example.com".parse().unwrap()).unwrap()])
        .unwrap()
        .build()
        .unwrap();
    assert!(matches!(
        biz.message("invalid").reply_markup(reply).send().await,
        Err(OperationError::Invalid(_))
    ));
    assert!(matches!(
        biz.photo(InputFile::file_id(FileId("fixture".into())))
            .reply_markup(web.clone())
            .send()
            .await,
        Err(OperationError::Invalid(_))
    ));
    assert!(matches!(
        biz.edit(MessageId(7), "invalid")
            .unwrap()
            .reply_markup(web)
            .send()
            .await,
        Err(OperationError::Invalid(_))
    ));
    assert!(matches!(
        chat.text("invalid")
            .reply_markup(ForceReply::new().input_field_placeholder(Some("x".repeat(65))))
            .send()
            .await,
        Err(OperationError::Invalid(_))
    ));
    let raw = InlineKeyboardMarkup::new([[InlineKeyboardButton::callback("Bad", "x".repeat(65))]]);
    assert!(matches!(
        chat.message("invalid").reply_markup(raw.clone()).send().await,
        Err(OperationError::Invalid(_))
    ));
    assert!(matches!(
        chat.replace_keyboard(MessageId(7), raw).send().await,
        Err(OperationError::Invalid(_))
    ));
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn reply_markup_on_media_and_copy_and_validation_after_setters() {
    let server = MockServer::start().await;
    let kb = ReplyKeyboard::new()
        .row([ReplyButton::contact("Phone").unwrap()])
        .unwrap()
        .resize(true)
        .build()
        .unwrap();
    Mock::given(method("POST"))
        .and(path_regex("(?i)/bot123:FIXTURE/sendphoto$"))
        .and(|r: &wiremock::Request| {
            let b = String::from_utf8_lossy(&r.body);
            b.contains("name=\"reply_markup\"")
                && b.contains(r#""request_contact":true"#)
                && b.contains(r#""resize_keyboard":true"#)
                && b.contains("photo-id")
        })
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok":true,"result":msg()})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path_regex("(?i)/bot123:FIXTURE/copymessage$"))
        .and(body_json(
            json!({"chat_id":123,"from_chat_id":456,"message_id":7,"reply_markup":{"remove_keyboard":true}}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok":true,"result":{"message_id":42}})))
        .expect(1)
        .mount(&server)
        .await;
    let chat = client(&server).chat(ChatId(123));
    chat.photo(InputFile::file_id(FileId("photo-id".into())))
        .reply_markup(kb.clone())
        .send()
        .await
        .unwrap();
    chat.copy_from(ChatId(456), MessageId(7))
        .reply_markup(KeyboardRemove::new())
        .send()
        .await
        .unwrap();

    let mut invalid_reply = ReplyParameters::new(MessageId(7)).chat_id(ChatId(456).into());
    invalid_reply.allow_sending_without_reply = Some(true);
    assert!(matches!(
        chat.text("invalid")
            .reply_markup(kb.clone())
            .reply_parameters(invalid_reply.clone())
            .send()
            .await,
        Err(OperationError::Invalid(_))
    ));
    assert!(matches!(
        chat.text("invalid")
            .reply_parameters(invalid_reply)
            .reply_markup(kb)
            .send()
            .await,
        Err(OperationError::Invalid(_))
    ));
    assert_eq!(server.received_requests().await.unwrap().len(), 2);
}

#[tokio::test]
async fn ordinary_messages_reject_special_buttons_before_http() {
    let server = MockServer::start().await;
    let bot = client(&server);
    let chat = bot.chat(ChatId(123));
    for raw in [
        json!({"inline_keyboard":[[{"text":"Pay","pay":true}]]}),
        json!({"inline_keyboard":[[{"text":"Game","callback_game":{}}]]}),
        json!({"inline_keyboard":[[{"text":"Ordinary","callback_data":"ok"},{"text":"Pay","pay":true}]]}),
    ] {
        let markup: InlineKeyboardMarkup = serde_json::from_value(raw).unwrap();
        assert!(matches!(
            chat.message("invalid").reply_markup(markup.clone()).send().await,
            Err(OperationError::Invalid(_))
        ));
        assert!(matches!(
            chat.text("invalid").reply_markup(markup.clone()).send().await,
            Err(OperationError::Invalid(_))
        ));
        assert!(matches!(
            chat.photo(InputFile::file_id(FileId("fixture".into())))
                .reply_markup(markup.clone())
                .send()
                .await,
            Err(OperationError::Invalid(_))
        ));
        assert!(matches!(
            chat.copy_from(ChatId(456), MessageId(7))
                .reply_markup(markup.clone())
                .send()
                .await,
            Err(OperationError::Invalid(_))
        ));
        assert!(matches!(
            chat.replace_keyboard(MessageId(7), markup.clone()).send().await,
            Err(OperationError::Invalid(_))
        ));
        assert!(matches!(
            bot.inline_message("inline").replace_keyboard(markup).send().await,
            Err(OperationError::Invalid(_))
        ));
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn callback_answer_optional_fields_and_validation() {
    let server = MockServer::start().await;
    for body in [
        json!({"callback_query_id":"bare"}),
        json!({"callback_query_id":"url","url":"https://example.com/","show_alert":false,"cache_time":0}),
        json!({"callback_query_id":"boundary","text":"я".repeat(200)}),
    ] {
        Mock::given(method("POST"))
            .and(path_regex("(?i)/bot123:FIXTURE/answercallbackquery$"))
            .and(body_json(body))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok":true,"result":true})))
            .expect(1)
            .mount(&server)
            .await;
    }
    let bot = client(&server);
    bot.answer_callback(CallbackQueryId("bare".into()))
        .send()
        .await
        .unwrap();
    bot.answer_callback(CallbackQueryId("url".into()))
        .url("https://example.com/".parse().unwrap())
        .show_alert(false)
        .cache_time(0)
        .send()
        .await
        .unwrap();
    bot.answer_callback(CallbackQueryId("boundary".into()))
        .text("я".repeat(200))
        .send()
        .await
        .unwrap();
    assert!(matches!(
        bot.answer_callback(CallbackQueryId(String::new())).send().await,
        Err(OperationError::Invalid(_))
    ));
    assert!(matches!(
        bot.answer_callback(CallbackQueryId("too-long".into()))
            .text("я".repeat(201))
            .send()
            .await,
        Err(OperationError::Invalid(_))
    ));
    assert_eq!(server.received_requests().await.unwrap().len(), 3);
}
