use laravel_telegraph::*;
use serde_json::{Value, json};
use teloxide_core::Bot;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_json, method, path_regex},
};

fn client(server: &MockServer) -> Telegraph {
    Telegraph::from_bot(Bot::new("123:FIXTURE").set_api_url(server.uri().parse().unwrap()))
}
fn msg(id: i32) -> Value {
    json!({"message_id":id,"date":1700000000,"chat":{"id":123,"type":"private","first_name":"Test"}})
}
async fn expect_json(server: &MockServer, endpoint: &str, body: Value, result: Value) {
    Mock::given(method("POST"))
        .and(path_regex(format!("(?i)/bot123:FIXTURE/{endpoint}$")))
        .and(body_json(body))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok":true,"result":result})))
        .expect(1)
        .mount(server)
        .await;
}
async fn expect_multipart(
    server: &MockServer,
    endpoint: &str,
    parts: Vec<(&'static str, &'static str)>,
    result: Value,
) {
    Mock::given(method("POST"))
        .and(path_regex(format!("(?i)/bot123:FIXTURE/{endpoint}$")))
        .and(move |r: &wiremock::Request| {
            let Some(boundary) = r
                .headers
                .get("content-type")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.split(';').find_map(|p| p.trim().strip_prefix("boundary=")))
            else {
                return false;
            };
            let b = String::from_utf8_lossy(&r.body);
            let delimiter = format!("--{}", boundary.trim_matches('"'));
            let fields: Vec<_> = b.split(&delimiter).filter_map(|p| p.split_once("\r\n\r\n")).collect();
            parts.iter().all(|(name, value)| {
                fields.iter().any(|(header, data)| {
                    if !header.contains(&format!("name=\"{name}\"")) {
                        return false;
                    }
                    if header.contains(value) || data.contains(value) {
                        return true;
                    }
                    data.trim_end_matches("\r\n")
                        .strip_prefix("attach://")
                        .is_some_and(|id| {
                            fields.iter().any(|(h, d)| {
                                h.contains(&format!("name=\"{id}\"")) && (h.contains(value) || d.contains(value))
                            })
                        })
                })
            })
        })
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok":true,"result":result})))
        .expect(1)
        .mount(server)
        .await;
}
#[tokio::test]
async fn edits_captions_media_and_business_scope() {
    let server = MockServer::start().await;
    expect_json(
        &server,
        "editMessageCaption",
        json!({"chat_id":123,"message_id":7}),
        msg(42),
    )
    .await;
    expect_json(
        &server,
        "editMessageCaption",
        json!({"chat_id":123,"message_id":7,"caption":"","business_connection_id":"business"}),
        msg(43),
    )
    .await;
    expect_json(
        &server,
        "editMessageText",
        json!({"inline_message_id":"inline","text":"edited","parse_mode":"HTML","disable_web_page_preview":true}),
        json!(true),
    )
    .await;
    expect_multipart(
        &server,
        "editMessageMedia",
        vec![
            ("chat_id", "123"),
            ("message_id", "7"),
            ("media", "file-id"),
            ("business_connection_id", "business"),
        ],
        msg(44),
    )
    .await;
    expect_multipart(
        &server,
        "editMessageMedia",
        vec![("inline_message_id", "inline"), ("media", "remote-id")],
        json!(true),
    )
    .await;
    let bot = client(&server);
    let chat = bot.chat(ChatId(123));
    let business = chat.in_business(BusinessConnectionId("business".into()));
    assert_eq!(chat.edit_caption(MessageId(7), None).send().await.unwrap().id.0, 42);
    assert_eq!(
        business
            .edit_caption(MessageId(7), Some(String::new()))
            .unwrap()
            .send()
            .await
            .unwrap()
            .id
            .0,
        43
    );
    let _: True = bot
        .inline_message("inline")
        .edit("edited")
        .without_preview()
        .send()
        .await
        .unwrap();
    let media = InputMedia::Photo(InputMediaPhoto::new(InputFile::file_id("file-id".into())));
    assert_eq!(
        business
            .edit_media(MessageId(7), media)
            .unwrap()
            .send()
            .await
            .unwrap()
            .id
            .0,
        44
    );
    let _: True = bot
        .inline_message("inline")
        .edit_media(RemoteMedia::photo(FileId("remote-id".into())))
        .send()
        .await
        .unwrap();
    assert!(
        chat.in_thread(ThreadId(MessageId(9)))
            .edit(MessageId(7), "invalid")
            .is_err()
    );
    assert!(business.forward_from(ChatId(456), MessageId(7)).is_err());
    server.verify().await;
}

#[tokio::test]
async fn message_operations_use_native_batch_and_business_endpoints() {
    let server = MockServer::start().await;
    for (endpoint, body, result) in [
        (
            "deleteMessages",
            json!({"chat_id":123,"message_ids":[8,7]}),
            json!(true),
        ),
        (
            "pinChatMessage",
            json!({"chat_id":123,"message_id":7,"disable_notification":true}),
            json!(true),
        ),
        (
            "unpinChatMessage",
            json!({"chat_id":123,"message_id":7,"business_connection_id":"business"}),
            json!(true),
        ),
        ("unpinAllChatMessages", json!({"chat_id":123}), json!(true)),
        (
            "copyMessage",
            json!({"chat_id":123,"from_chat_id":456,"message_id":7,"caption":""}),
            json!({"message_id":41}),
        ),
        (
            "forwardMessages",
            json!({"chat_id":123,"from_chat_id":456,"message_ids":[7,8],"message_thread_id":9}),
            json!([{"message_id":42},{"message_id":43}]),
        ),
        (
            "copyMessages",
            json!({"chat_id":123,"from_chat_id":456,"message_ids":[7,8]}),
            json!([{"message_id":44}]),
        ),
        (
            "readBusinessMessage",
            json!({"chat_id":123,"message_id":7,"business_connection_id":"business"}),
            json!(true),
        ),
        (
            "deleteBusinessMessages",
            json!({"business_connection_id":"business","message_ids":[7,8]}),
            json!(true),
        ),
    ] {
        expect_json(&server, endpoint, body, result).await;
    }
    let bot = client(&server);
    let chat = bot.chat(ChatId(123));
    let ids = vec![MessageId(7), MessageId(8)];
    chat.delete_messages(vec![MessageId(8), MessageId(7)])
        .unwrap()
        .send()
        .await
        .unwrap();
    chat.pin_message(MessageId(7))
        .disable_notification(true)
        .send()
        .await
        .unwrap();
    chat.in_business(BusinessConnectionId("business".into()))
        .unpin_message(MessageId(7))
        .unwrap()
        .send()
        .await
        .unwrap();
    chat.unpin_all_messages().send().await.unwrap();
    assert_eq!(
        chat.copy_from(ChatId(456), MessageId(7))
            .caption("")
            .send()
            .await
            .unwrap(),
        MessageId(41)
    );
    assert_eq!(
        chat.in_thread(ThreadId(MessageId(9)))
            .forward_messages_from(ChatId(456), ids.clone())
            .unwrap()
            .send()
            .await
            .unwrap(),
        vec![MessageId(42), MessageId(43)]
    );
    assert_eq!(
        chat.copy_messages_from(ChatId(456), ids.clone())
            .unwrap()
            .send()
            .await
            .unwrap(),
        vec![MessageId(44)]
    );
    bot.read_business_message(BusinessConnectionId("business".into()), ChatId(123), MessageId(7))
        .send()
        .await
        .unwrap();
    bot.delete_business_messages(BusinessConnectionId("business".into()), ids)
        .unwrap()
        .send()
        .await
        .unwrap();
    assert!(chat.delete_messages(vec![]).is_err());
    assert!(
        chat.forward_messages_from(ChatId(456), vec![MessageId(7), MessageId(7)])
            .is_err()
    );
    assert!(chat.delete_messages(vec![MessageId(1); 101]).is_err());
    server.verify().await;
}

#[tokio::test]
async fn individual_media_requests_and_file_sources() {
    let server = MockServer::start().await;
    for (endpoint, parts) in [
        (
            "sendPhoto",
            vec![
                ("photo", "photo-id"),
                ("caption", "😀bold"),
                ("caption_entities", "\"offset\":2"),
            ],
        ),
        (
            "sendAudio",
            vec![
                ("audio", "audio-id"),
                ("performer", "Artist"),
                ("title", "Song"),
                ("duration", "17"),
            ],
        ),
        (
            "sendVideo",
            vec![
                ("video", "video-id"),
                ("width", "640"),
                ("thumbnail", "thumb.jpg"),
                ("thumbnail", "thumb-bytes"),
            ],
        ),
        ("sendVideoNote", vec![("video_note", "note-id"), ("length", "320")]),
        (
            "sendAnimation",
            vec![
                ("animation", "https://example.com/animation.gif"),
                ("caption", "Animation"),
                ("parse_mode", "MarkdownV2"),
            ],
        ),
        ("sendSticker", vec![("sticker", "sticker-id"), ("emoji", "😀")]),
        (
            "sendDocument",
            vec![
                ("document", "local.txt"),
                ("document", "local-file-content"),
                ("disable_content_type_detection", "true"),
            ],
        ),
    ] {
        expect_multipart(&server, endpoint, parts, msg(42)).await;
    }
    let chat = client(&server).chat(ChatId(123));
    let file = |id: &str| InputFile::file_id(FileId(id.into()));
    chat.photo(file("photo-id"))
        .caption("😀bold")
        .entities([MessageEntity::bold(2, 4)])
        .send()
        .await
        .unwrap();
    chat.audio(file("audio-id"))
        .performer("Artist")
        .title("Song")
        .duration(17)
        .send()
        .await
        .unwrap();
    chat.video(file("video-id"))
        .width(640)
        .thumbnail(InputFile::memory(b"thumb-bytes".to_vec()).file_name("thumb.jpg"))
        .send()
        .await
        .unwrap();
    chat.video_note(file("note-id")).length(320).send().await.unwrap();
    chat.animation(InputFile::url("https://example.com/animation.gif".parse().unwrap()))
        .caption("Animation")
        .parse_mode(ParseMode::MarkdownV2)
        .send()
        .await
        .unwrap();
    chat.sticker_request(file("sticker-id"))
        .emoji("😀")
        .send()
        .await
        .unwrap();
    let path = std::env::temp_dir().join(format!("telegraph-m1-{}-local.txt", std::process::id()));
    std::fs::write(&path, "local-file-content").unwrap();
    let result = chat
        .document_request(InputFile::file(&path).file_name("local.txt"))
        .without_content_type_detection(true)
        .send()
        .await;
    std::fs::remove_file(&path).unwrap();
    result.unwrap();
    let error = chat.document_request(InputFile::file(&path)).send().await.unwrap_err();
    assert!(matches!(
        error,
        OperationError::Telegram(Error::FileIo | Error::Transport | Error::InvalidResponse)
    ));
    assert!(!format!("{error:?} {error}").contains("telegraph-m1-"));
    server.verify().await;
}

#[tokio::test]
async fn albums_preserve_order_and_reject_invalid_types() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path_regex("(?i)/bot123:FIXTURE/sendmediagroup$"))
        .and(|r: &wiremock::Request| {
            let b = String::from_utf8_lossy(&r.body);
            match (b.find("first-id"), b.find("second-id")) {
                (Some(a), Some(z)) => a < z && b.contains("first-caption") && b.contains("second-caption"),
                _ => false,
            }
        })
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok":true,"result":[msg(42),msg(43)]})))
        .expect(1)
        .mount(&server)
        .await;
    let chat = client(&server).chat(ChatId(123));
    let first =
        InputMedia::Photo(InputMediaPhoto::new(InputFile::file_id(FileId("first-id".into()))).caption("first-caption"));
    let second = InputMedia::Video(
        InputMediaVideo::new(InputFile::file_id(FileId("second-id".into()))).caption("second-caption"),
    );
    let audio = InputMedia::Audio(InputMediaAudio::new(InputFile::file_id(FileId("audio-id".into()))));
    let animation = InputMedia::Animation(InputMediaAnimation::new(InputFile::file_id(FileId(
        "animation-id".into(),
    ))));
    assert!(chat.media_group(vec![first.clone(), audio]).is_err());
    assert!(chat.media_group(vec![first.clone(), animation]).is_err());
    assert!(chat.media_group(vec![first.clone(); 11]).is_err());
    let messages = chat.media_group(vec![first, second]).unwrap().send().await.unwrap();
    assert_eq!(messages.iter().map(|m| m.id.0).collect::<Vec<_>>(), vec![42, 43]);
    server.verify().await;
}

#[tokio::test]
async fn non_file_media_payloads() {
    let server = MockServer::start().await;
    for (endpoint, body) in [
        (
            "sendLocation",
            json!({"chat_id":123,"latitude":12.5,"longitude":34.5,"message_thread_id":7,"disable_notification":true}),
        ),
        (
            "sendContact",
            json!({"chat_id":123,"phone_number":"+10000000000","first_name":"Test","last_name":"User"}),
        ),
        (
            "sendVenue",
            json!({"chat_id":123,"latitude":12.5,"longitude":34.5,"title":"Venue","address":"Address"}),
        ),
        ("sendDice", json!({"chat_id":123,"emoji":"🎲","protect_content":true})),
    ] {
        expect_json(&server, endpoint, body, msg(42)).await;
    }
    let chat = client(&server).chat(ChatId(123));
    chat.in_thread(ThreadId(MessageId(7)))
        .location(12.5, 34.5)
        .silent()
        .send()
        .await
        .unwrap();
    chat.contact("+10000000000", "Test")
        .last_name("User")
        .send()
        .await
        .unwrap();
    chat.venue(12.5, 34.5, "Venue", "Address").send().await.unwrap();
    chat.dice().emoji(DiceEmoji::Dice).protected().send().await.unwrap();
    server.verify().await;
}

#[tokio::test]
async fn business_invalid_combinations_never_reach_transport() {
    let server = MockServer::start().await;
    let chat = client(&server).chat(ChatId(123));
    let business = chat.in_business(BusinessConnectionId("business".into()));
    let reply = ReplyParameters::new(MessageId(7)).chat_id(ChatId(456).into());
    let mut false_reply = ReplyParameters::new(MessageId(7));
    false_reply.allow_sending_without_reply = Some(false);
    assert!(matches!(
        business.message("invalid").remove_reply_keyboard().send().await,
        Err(OperationError::Invalid(_))
    ));
    assert!(matches!(
        business.message("invalid").reply_parameters(reply.clone()).send().await,
        Err(OperationError::Invalid(_))
    ));
    assert!(matches!(
        business.text("invalid").reply_parameters(false_reply).send().await,
        Err(OperationError::Invalid(_))
    ));
    assert!(matches!(
        business
            .photo(InputFile::file_id(FileId("fixture".into())))
            .reply_parameters(reply)
            .send()
            .await,
        Err(OperationError::Invalid(_))
    ));
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn advanced_reply_parameters_are_validated_for_unscoped_messages_and_photos() {
    let server = MockServer::start().await;
    let chat = client(&server).chat(ChatId(123));
    let mut conflicting = ReplyParameters::new(MessageId(7));
    conflicting.quote_parse_mode = Some("HTML".into());
    conflicting.quote_entities = Some(vec![MessageEntity::bold(0, 1)]);
    assert!(matches!(
        chat.message("invalid")
            .reply_parameters(conflicting.clone())
            .send()
            .await,
        Err(OperationError::Invalid(_))
    ));
    assert!(matches!(
        chat.message("invalid")
            .photo(InputFile::file_id(FileId("fixture".into())))
            .reply_parameters(conflicting)
            .send()
            .await,
        Err(OperationError::Invalid(_))
    ));
    let mut cross_chat = ReplyParameters::new(MessageId(7)).chat_id(ChatId(456).into());
    cross_chat.allow_sending_without_reply = Some(true);
    assert!(matches!(
        chat.message("invalid").reply_parameters(cross_chat).send().await,
        Err(OperationError::Invalid(_))
    ));
    assert!(server.received_requests().await.unwrap().is_empty());
}
