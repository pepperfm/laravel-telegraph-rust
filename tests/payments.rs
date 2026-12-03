#[path = "support/m6.rs"]
mod support;
use laravel_telegraph::telegram_types::*;
use laravel_telegraph::{ChatId, Error, MessageId, OperationError, ThreadId};
use serde_json::{Value, json};
use support::*;
use wiremock::MockServer;

fn invoice_message(currency: &str) -> Value {
    json!({"message_id":7,"date":1700000000,"chat":{"id":123,"type":"private","first_name":"User"},
        "invoice":{"title":"Title","description":"Description","start_parameter":"","currency":currency,"total_amount":100}})
}

fn game_message(text: &str) -> Value {
    json!({"message_id":7,"date":1700000000,"chat":{"id":123,"type":"private","first_name":"User"},
        "game":{"title":"Fixture game","description":"Description","photo":[{"file_id":"fixture-photo","file_unique_id":"unique-photo","width":320,"height":240}],"text":text}})
}
fn price() -> [LabeledPrice; 1] {
    [LabeledPrice::new("Product", 100)]
}

#[tokio::test]
async fn invoices_shipping_and_stars_use_native_payloads() {
    let server = MockServer::start().await;
    let bot = client(&server);
    let chat = bot.chat(ChatId(123));
    let markup = InlineKeyboardMarkup::new([[InlineKeyboardButton::pay("Buy")]]);
    expect(&server,"sendInvoice",json!({"chat_id":123,"title":"Title","description":"Description","payload":"order","currency":"XTR","prices":[{"label":"Product","amount":100}],"message_thread_id":9,"reply_markup":markup}),invoice_message("XTR")).await;
    let sent = chat
        .in_thread(ThreadId(MessageId(9)))
        .invoice("Title", "Description", "order", "XTR", price())
        .unwrap()
        .reply_markup(markup)
        .send()
        .await
        .unwrap();
    let invoice = sent.invoice().unwrap();
    assert_eq!(invoice.currency, "XTR");
    assert_eq!(invoice.total_amount, 100);
    expect(&server,"sendInvoice",json!({"chat_id":123,"title":"Title","description":"Description","payload":"order","currency":"USD","prices":[{"label":"Product","amount":100}],"provider_token":"fixture-provider","max_tip_amount":50,"suggested_tip_amounts":[10,20],"need_shipping_address":true,"is_flexible":true}),invoice_message("USD")).await;
    let sent = chat
        .invoice("Title", "Description", "order", "USD", price())
        .provider_token("fixture-provider")
        .max_tip_amount(50)
        .suggested_tips([10, 20])
        .need_shipping_address(true)
        .flexible(true)
        .send()
        .await
        .unwrap();
    let invoice = sent.invoice().unwrap();
    assert_eq!(invoice.currency, "USD");
    assert_eq!(invoice.total_amount, 100);
    expect(&server,"createInvoiceLink",json!({"title":"Title","description":"Description","payload":"order","currency":"XTR","prices":[{"label":"Product","amount":100}],"subscription_period":2592000}),json!("https://t.me/$fixture")).await;
    assert_eq!(
        bot.invoice_link("Title", "Description", "order", "XTR", price())
            .subscription_period(Seconds::from_seconds(2_592_000))
            .send()
            .await
            .unwrap(),
        "https://t.me/$fixture"
    );
    let option = ShippingOption::new("standard", "Standard", [LabeledPrice::new("Postage", 25)]);
    expect(
        &server,
        "answerShippingQuery",
        json!({"shipping_query_id":"shipping","ok":true,"shipping_options":[option]}),
        json!(true),
    )
    .await;
    bot.answer_shipping(ShippingQueryId("shipping".into()), true)
        .shipping_options([option])
        .send()
        .await
        .unwrap();
    expect(
        &server,
        "answerShippingQuery",
        json!({"shipping_query_id":"rejected","ok":false,"error_message":"Unavailable"}),
        json!(true),
    )
    .await;
    bot.answer_shipping(ShippingQueryId("rejected".into()), false)
        .error_message("Unavailable")
        .send()
        .await
        .unwrap();
    expect(
        &server,
        "answerPreCheckoutQuery",
        json!({"pre_checkout_query_id":"checkout","ok":true}),
        json!(true),
    )
    .await;
    bot.answer_pre_checkout(PreCheckoutQueryId("checkout".into()), true)
        .send()
        .await
        .unwrap();
    expect(
        &server,
        "refundStarPayment",
        json!({"user_id":123,"telegram_payment_charge_id":"charge"}),
        json!(true),
    )
    .await;
    bot.refund_star_payment(UserId(123), TelegramTransactionId("charge".into()))
        .unwrap()
        .send()
        .await
        .unwrap();
    server.verify().await;
}

#[tokio::test]
async fn invalid_payment_combinations_fail_before_http() {
    let server = MockServer::start().await;
    let bot = client(&server);
    let chat = bot.chat(ChatId(123));
    assert!(invalid(
        chat.invoice("", "Description", "order", "XTR", price()).send().await
    ));
    assert!(invalid(
        chat.invoice("Title", "Description", "é".repeat(65), "XTR", price())
            .send()
            .await
    ));
    assert!(invalid(
        chat.invoice("Title", "Description", "order", "xtr", price())
            .send()
            .await
    ));
    assert!(invalid(
        chat.invoice("Title", "Description", "order", "XTR", []).send().await
    ));
    assert!(invalid(
        chat.invoice("Title", "Description", "order", "XTR", [LabeledPrice::new("zero", 0)])
            .send()
            .await
    ));
    assert!(invalid(
        chat.invoice(
            "Title",
            "Description",
            "order",
            "XTR",
            [LabeledPrice::new("one", 1), LabeledPrice::new("two", 2)]
        )
        .send()
        .await
    ));
    assert!(invalid(
        chat.invoice("Title", "Description", "order", "USD", price())
            .send()
            .await
    ));
    let result = chat
        .invoice("Title", "Description", "order", "XTR", price())
        .provider_token("fixture-private-value")
        .send()
        .await;
    let error = result.unwrap_err();
    assert!(matches!(error, OperationError::Invalid(_)));
    assert!(!format!("{error} {error:?}").contains("fixture-private-value"));
    assert!(invalid(
        chat.invoice("Title", "Description", "order", "XTR", price())
            .max_tip_amount(1)
            .send()
            .await
    ));
    assert!(invalid(
        chat.invoice("Title", "Description", "order", "USD", price())
            .provider_token("fixture")
            .max_tip_amount(50)
            .suggested_tips([20, 10])
            .send()
            .await
    ));
    assert!(invalid(
        chat.invoice("Title", "Description", "order", "XTR", price())
            .need_shipping_address(true)
            .send()
            .await
    ));
    let markup = InlineKeyboardMarkup::new([[
        InlineKeyboardButton::callback("Not pay", "callback"),
        InlineKeyboardButton::pay("Pay"),
    ]]);
    assert!(invalid(
        chat.invoice("Title", "Description", "order", "XTR", price())
            .reply_markup(markup)
            .send()
            .await
    ));
    assert!(
        chat.in_business(BusinessConnectionId("business".into()))
            .invoice("Title", "Description", "order", "XTR", price())
            .is_err()
    );
    assert!(invalid(
        bot.invoice_link("Title", "Description", "order", "XTR", price())
            .subscription_period(Seconds::from_seconds(100))
            .send()
            .await
    ));
    assert!(invalid(
        bot.invoice_link("Title", "Description", "order", "USD", price())
            .provider_token("fixture")
            .business_connection(BusinessConnectionId("business".into()))
            .send()
            .await
    ));
    assert!(invalid(
        bot.answer_shipping(ShippingQueryId("shipping".into()), true)
            .send()
            .await
    ));
    assert!(invalid(
        bot.answer_shipping(ShippingQueryId("shipping".into()), false)
            .send()
            .await
    ));
    assert!(invalid(
        bot.answer_shipping(ShippingQueryId("shipping".into()), true)
            .error_message("bad")
            .shipping_options([ShippingOption::new("s", "Title", price())])
            .send()
            .await
    ));
    assert!(
        bot.refund_star_payment(UserId(0), TelegramTransactionId("charge".into()))
            .is_err()
    );
    assert!(
        bot.refund_star_payment(UserId(123), TelegramTransactionId("".into()))
            .is_err()
    );
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn game_buttons_and_scores_use_dedicated_endpoints() {
    let server = MockServer::start().await;
    let bot = client(&server);
    let chat = bot.chat(ChatId(123));
    let markup = InlineKeyboardMarkup::new([[InlineKeyboardButton::callback_game("Play", CallbackGame {})]]);
    expect(
        &server,
        "sendGame",
        json!({"chat_id":123,"game_short_name":"fixture","reply_markup":markup,"message_thread_id":9}),
        game_message("Start"),
    )
    .await;
    let sent = chat
        .in_thread(ThreadId(MessageId(9)))
        .game("fixture")
        .reply_markup(markup.clone())
        .send()
        .await
        .unwrap();
    let game = sent.game().unwrap();
    assert_eq!(game.title, "Fixture game");
    assert_eq!(game.photo[0].width, 320);
    assert_eq!(game.text.as_deref(), Some("Start"));
    expect(
        &server,
        "setGameScore",
        json!({"user_id":123,"score":100,"chat_id":123,"message_id":7,"force":true}),
        game_message("Score: 100"),
    )
    .await;
    let scored = chat
        .set_game_score(MessageId(7), UserId(123), 100)
        .unwrap()
        .force(true)
        .send()
        .await
        .unwrap();
    assert_eq!(scored.game().unwrap().text.as_deref(), Some("Score: 100"));
    expect(
        &server,
        "setGameScore",
        json!({"user_id":123,"score":0,"inline_message_id":"inline","disable_edit_message":true}),
        json!(true),
    )
    .await;
    bot.set_inline_game_score("inline", UserId(123), 0)
        .unwrap()
        .disable_edit_message(true)
        .send()
        .await
        .unwrap();
    assert!(invalid(chat.game(" ").send().await));
    assert!(invalid(
        chat.in_business(BusinessConnectionId("business".into()))
            .game("fixture")
            .reply_markup(markup.clone())
            .send()
            .await
    ));
    assert!(invalid(chat.text("Not a game").reply_markup(markup).send().await));
    assert!(
        bot.chat(ChatId(-123))
            .set_game_score(MessageId(7), UserId(123), 100)
            .is_err()
    );
    assert!(
        bot.chat(ChatId(i64::MAX))
            .set_game_score(MessageId(7), UserId(123), 100)
            .is_err()
    );
    server.verify().await;
    assert_eq!(server.received_requests().await.unwrap().len(), 3);
}

#[tokio::test]
async fn payment_failures_do_not_expose_provider_credentials() {
    use wiremock::{Mock, ResponseTemplate, matchers::method};
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(502).set_body_string("fixture-private-provider"))
        .expect(1)
        .mount(&server)
        .await;
    let error = client(&server)
        .chat(ChatId(123))
        .invoice("Title", "Description", "order", "USD", price())
        .provider_token("fixture-private-provider")
        .send()
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        OperationError::Telegram(Error::InvalidResponse | Error::Transport)
    ));
    assert!(!format!("{error} {error:?}").contains("fixture-private-provider"));
    server.verify().await;
}

#[tokio::test]
async fn native_business_connection_and_payment_events() {
    let server = MockServer::start().await;
    let bot = client(&server);
    let user = json!({"id":123,"is_bot":false,"first_name":"User"});
    expect(
        &server,
        "getBusinessConnection",
        json!({"business_connection_id":"business"}),
        json!({"id":"business","user":user,"user_chat_id":123,"date":1700000000,"is_enabled":true}),
    )
    .await;
    assert_eq!(
        bot.business_connection(BusinessConnectionId("business".into()))
            .unwrap()
            .send()
            .await
            .unwrap()
            .id
            .0,
        "business"
    );
    assert!(bot.business_connection(BusinessConnectionId("".into())).is_err());
    let successful: SuccessfulPayment = serde_json::from_value(json!({"currency":"XTR","total_amount":100,"invoice_payload":"order","telegram_payment_charge_id":"charge","provider_payment_charge_id":"provider","is_recurring":true,"is_first_recurring":true,"subscription_expiration_date":1700000000})).unwrap();
    assert_eq!(successful.total_amount, 100);
    assert!(successful.is_recurring);
    let refunded: RefundedPayment = serde_json::from_value(
        json!({"currency":"XTR","total_amount":100,"invoice_payload":"order","telegram_payment_charge_id":"charge"}),
    )
    .unwrap();
    assert_eq!(refunded.telegram_payment_charge_id.0, "charge");
    server.verify().await;
}
