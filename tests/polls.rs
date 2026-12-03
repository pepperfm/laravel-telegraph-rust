#[path = "support/m6.rs"]
mod support;
use laravel_telegraph::telegram_types::*;
use laravel_telegraph::{ChatId, MessageId, ThreadId};
use serde_json::{Value, json};
use support::*;
use wiremock::MockServer;

fn poll_result(closed: bool) -> serde_json::Value {
    json!({"id":"poll-id","question":"Question","options":[{"text":"A","voter_count":0},{"text":"B","voter_count":0}],"total_voter_count":0,"is_closed":closed,"is_anonymous":true,"type":"quiz","allows_multiple_answers":false,"correct_option_id":1})
}

#[tokio::test]
async fn poll_quiz_and_stop_use_native_scopes_and_results() {
    let server = MockServer::start().await;
    let bot = client(&server);
    let chat = bot.chat(ChatId(123));
    let markup = InlineKeyboardMarkup::new([[InlineKeyboardButton::callback("Next", "next")]]);
    let mut result = message();
    result.as_object_mut().unwrap().remove("text");
    result["poll"] = poll_result(false);
    expect(&server,"sendPoll",json!({"chat_id":123,"question":"Question","options":[{"text":"A"},{"text":"B"}],"type":"quiz","correct_option_id":1,"explanation":"Because","open_period":10,"is_anonymous":false,"disable_notification":true,"message_thread_id":9,"reply_markup":markup}),result).await;
    expect(
        &server,
        "stopPoll",
        json!({"chat_id":123,"message_id":7,"business_connection_id":"business","reply_markup":markup}),
        poll_result(true),
    )
    .await;
    expect(&server,"sendPoll",json!({"chat_id":123,"question":"Regular","options":[{"text":"A"},{"text":"B"}],"allows_multiple_answers":true,"business_connection_id":"business"}),message()).await;
    let sent = chat
        .in_thread(ThreadId(MessageId(9)))
        .poll("Question", ["A", "B"])
        .quiz(1)
        .explanation("Because")
        .open_period(10)
        .anonymous(false)
        .silent()
        .reply_markup(markup.clone())
        .send()
        .await
        .unwrap();
    assert_eq!(sent.poll().unwrap().correct_option_id, Some(1));
    let stopped = chat
        .in_business(BusinessConnectionId("business".into()))
        .stop_poll(MessageId(7))
        .unwrap()
        .reply_markup(markup)
        .send()
        .await
        .unwrap();
    assert!(stopped.is_closed);
    chat.in_business(BusinessConnectionId("business".into()))
        .poll("Regular", ["A", "B"])
        .multiple_answers(true)
        .send()
        .await
        .unwrap();
    server.verify().await;
}

#[tokio::test]
async fn invalid_polls_fail_before_http() {
    let server = MockServer::start().await;
    let bot = client(&server);
    let chat = bot.chat(ChatId(123));
    assert!(invalid(chat.poll("", ["a", "b"]).send().await));
    assert!(invalid(chat.poll("q", ["a"]).send().await));
    assert!(invalid(chat.poll("q", ["", "b"]).send().await));
    assert!(invalid(chat.poll("q", ["a", "b"]).quiz(2).send().await));
    assert!(invalid(
        chat.poll("q", ["a", "b"]).quiz(0).multiple_answers(true).send().await
    ));
    assert!(invalid(chat.poll("q", ["a", "b"]).explanation("no").send().await));
    assert!(invalid(
        chat.poll("q", ["a", "b"])
            .quiz(0)
            .explanation("a\nb\nc\nd")
            .send()
            .await
    ));
    assert!(invalid(chat.poll("q", ["a", "b"]).open_period(4).send().await));
    assert!(invalid(chat.poll("q", ["a", "b"]).open_period(601).send().await));
    assert!(invalid(chat.stop_poll(MessageId(0)).send().await));
    assert!(chat.in_thread(ThreadId(MessageId(9))).stop_poll(MessageId(7)).is_err());
    let markup = InlineKeyboardMarkup::new([[InlineKeyboardButton::callback("Next", "next")]]);
    assert!(invalid(
        chat.in_business(BusinessConnectionId("business".into()))
            .poll("q", ["a", "b"])
            .reply_markup(markup)
            .send()
            .await
    ));
    let invalid_option = InputPollOption::new("a").text_entities(vec![MessageEntity::bold(0, 1)]);
    assert!(invalid(
        chat.poll("q", [invalid_option, InputPollOption::new("b")]).send().await
    ));
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as u32;
    assert!(invalid(
        chat.poll("q", ["a", "b"])
            .close_at(now + 30)
            .unwrap()
            .open_period(10)
            .send()
            .await
    ));
    assert!(invalid(
        chat.poll("q", ["a", "b"]).close_at(now + 1000).unwrap().send().await
    ));
    assert!(server.received_requests().await.unwrap().is_empty());
}

pub fn message() -> Value {
    json!({"message_id":7,"date":1700000000,"chat":{"id":123,"type":"private","first_name":"User"},"text":"fixture"})
}

#[tokio::test]
async fn poll_absolute_deadline_and_native_custom_emoji() {
    let server = MockServer::start().await;
    let bot = client(&server);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as u32;
    let date = now + 60;
    let option = InputPollOption::new("🐧").text_entities(vec![MessageEntity::new(
        MessageEntityKind::CustomEmoji {
            custom_emoji_id: CustomEmojiId("fixture".into()),
        },
        0,
        2,
    )]);
    expect(
        &server,
        "sendPoll",
        json!({"chat_id":123,"question":"q","options":[option,{"text":"b"}],"close_date":date}),
        message(),
    )
    .await;
    bot.chat(ChatId(123))
        .poll("q", [option, InputPollOption::new("b")])
        .close_at(date)
        .unwrap()
        .send()
        .await
        .unwrap();
    server.verify().await;
}

#[tokio::test]
async fn bot_api_9_1_accepts_twelve_options() {
    let server = MockServer::start().await;
    let bot = client(&server);
    let chat = bot.chat(ChatId(123));
    let options: Vec<_> = (0..12).map(|i| InputPollOption::new(format!("Option {i}"))).collect();
    expect(
        &server,
        "sendPoll",
        json!({"chat_id":123,"question":"q","options":options,"type":"quiz","correct_option_id":11}),
        message(),
    )
    .await;
    chat.poll("q", options).quiz(11).send().await.unwrap();
    assert!(invalid(
        chat.poll("q", (0..13).map(|i| format!("Option {i}"))).send().await
    ));
    server.verify().await;
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
}
