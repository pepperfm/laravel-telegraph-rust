#[path = "support/m6.rs"]
mod support;
use laravel_telegraph::telegram_types::*;
use serde_json::json;
use support::{client, expect, invalid};
use wiremock::MockServer;

fn article(id: &str) -> InlineQueryResultArticle {
    InlineQueryResultArticle::new(
        id,
        "Article",
        InputMessageContent::Text(InputMessageContentText::new("content")),
    )
}
#[tokio::test]
async fn heterogeneous_native_results_and_pagination() {
    let server = MockServer::start().await;
    let bot = client(&server);
    let url = url::Url::parse("https://example.com/media").unwrap();
    let file = FileId("file".into());
    let markup = InlineKeyboardMarkup::new([[InlineKeyboardButton::callback("Next", "next")]]);
    let results: Vec<InlineQueryResult> = vec![
        article("article").reply_markup(markup).into(),
        InlineQueryResultAudio::new("audio", url.clone(), "Audio").into(),
        InlineQueryResultCachedAudio::new("cached-audio", file.clone()).into(),
        InlineQueryResultContact::new("contact", "+10000000000", "Contact").into(),
        serde_json::from_value(
            json!({"type":"document","id":"doc","title":"Document","document_url":url,"mime_type":"application/pdf"}),
        )
        .unwrap(),
        InlineQueryResultCachedDocument::new("cached-doc", "Document", file.clone()).into(),
        InlineQueryResultGif::new("gif", url.clone(), url.clone()).into(),
        InlineQueryResultCachedGif::new("cached-gif", file.clone()).into(),
        InlineQueryResultLocation::new("location", "Location", 10.0, 20.0).into(),
        InlineQueryResultMpeg4Gif::new("mpeg", url.clone(), url.clone()).into(),
        InlineQueryResultCachedMpeg4Gif::new("cached-mpeg", file.clone()).into(),
        InlineQueryResultPhoto::new("photo", url.clone(), url.clone()).into(),
        InlineQueryResultCachedPhoto::new("cached-photo", file.clone()).into(),
        InlineQueryResultCachedSticker::new("cached-sticker", file.clone()).into(),
        InlineQueryResultVenue::new("venue", 10.0, 20.0, "Venue", "Address").into(),
        InlineQueryResultVideo::new("video", url.clone(), "video/mp4".parse().unwrap(), url.clone(), "Video").into(),
        InlineQueryResultCachedVideo::new("cached-video", file.clone(), "Video").into(),
        InlineQueryResultVoice::new("voice", url, "Voice").into(),
        InlineQueryResultCachedVoice::new("cached-voice", file, "Voice").into(),
        InlineQueryResultGame::new("game", "fixture")
            .reply_markup(InlineKeyboardMarkup::new([[InlineKeyboardButton::callback_game(
                "Play",
                CallbackGame {},
            )]]))
            .into(),
    ];
    let serialized = serde_json::to_value(&results).unwrap();
    let types: Vec<_> = serialized
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value["type"].as_str().unwrap())
        .collect();
    assert_eq!(
        types,
        [
            "article",
            "audio",
            "audio",
            "contact",
            "document",
            "document",
            "gif",
            "gif",
            "location",
            "mpeg4_gif",
            "mpeg4_gif",
            "photo",
            "photo",
            "sticker",
            "venue",
            "video",
            "video",
            "voice",
            "voice",
            "game"
        ]
    );
    assert_eq!(serialized[2]["audio_file_id"], "file");
    assert_eq!(serialized[11]["photo_url"], "https://example.com/media");
    assert_eq!(
        serialized[19]["reply_markup"]["inline_keyboard"][0][0]["callback_game"],
        json!({})
    );
    let button = InlineQueryResultsButton {
        text: "Open".into(),
        kind: InlineQueryResultsButtonKind::StartParameter("start_1".into()),
    };
    expect(&server,"answerInlineQuery",json!({"inline_query_id":"query","results":serialized,"cache_time":0,"is_personal":true,"next_offset":"next","button":{"text":"Open","start_parameter":"start_1"}}),json!(true)).await;
    bot.answer_inline_query(InlineQueryId("query".into()), results)
        .cache_time(0)
        .personal(true)
        .next_offset("next")
        .button(button)
        .send()
        .await
        .unwrap();
    expect(
        &server,
        "answerInlineQuery",
        json!({"inline_query_id":"empty","results":[],"next_offset":""}),
        json!(true),
    )
    .await;
    bot.answer_inline_query(InlineQueryId("empty".into()), [])
        .next_offset("")
        .send()
        .await
        .unwrap();
    server.verify().await;
}

#[tokio::test]
async fn invalid_inline_envelopes_do_not_send_requests() {
    let server = MockServer::start().await;
    let bot = client(&server);
    let id = InlineQueryId("query".into());
    assert!(invalid(
        bot.answer_inline_query(InlineQueryId("".into()), []).send().await
    ));
    assert!(invalid(
        bot.answer_inline_query(id.clone(), [article("").into()]).send().await
    ));
    assert!(invalid(
        bot.answer_inline_query(id.clone(), [article("dup").into(), article("dup").into()])
            .send()
            .await
    ));
    assert!(invalid(
        bot.answer_inline_query(id.clone(), [article(&"é".repeat(33)).into()])
            .send()
            .await
    ));
    assert!(invalid(
        bot.answer_inline_query(id.clone(), (0..51).map(|i| article(&i.to_string()).into()))
            .send()
            .await
    ));
    assert!(invalid(
        bot.answer_inline_query(id.clone(), [])
            .next_offset("x".repeat(65))
            .send()
            .await
    ));
    let button = InlineQueryResultsButton {
        text: "Open".into(),
        kind: InlineQueryResultsButtonKind::StartParameter("bad param".into()),
    };
    assert!(invalid(
        bot.answer_inline_query(id.clone(), []).button(button).send().await
    ));
    let markup = InlineKeyboardMarkup::new([[InlineKeyboardButton::pay("Pay")]]);
    assert!(invalid(
        bot.answer_inline_query(id.clone(), [article("a").reply_markup(markup).into()])
            .send()
            .await
    ));
    let markup = InlineKeyboardMarkup::new([[InlineKeyboardButton::callback("Wrong", "wrong")]]);
    assert!(invalid(
        bot.answer_inline_query(
            id,
            [InlineQueryResultGame::new("game", "fixture")
                .reply_markup(markup)
                .into()]
        )
        .send()
        .await
    ));
    assert!(server.received_requests().await.unwrap().is_empty());
}

fn invoice_content(prices: Vec<LabeledPrice>) -> InputMessageContent {
    InputMessageContent::Invoice(
        serde_json::from_value(json!({
            "title":"Product","description":"Description","payload":"order","currency":"XTR","prices":prices
        }))
        .unwrap(),
    )
}

#[tokio::test]
async fn invoice_content_accepts_pay_keyboard_across_result_variants() {
    let server = MockServer::start().await;
    let bot = client(&server);
    let content = invoice_content(vec![LabeledPrice::new("Product", 100)]);
    let markup = InlineKeyboardMarkup::new([[InlineKeyboardButton::pay("Buy")]]);
    let results: Vec<InlineQueryResult> = vec![
        InlineQueryResultArticle::new("article", "Invoice", content.clone())
            .reply_markup(markup.clone())
            .into(),
        InlineQueryResultCachedPhoto::new("photo", FileId("fixture".into()))
            .input_message_content(content)
            .reply_markup(markup)
            .into(),
    ];
    expect(
        &server,
        "answerInlineQuery",
        json!({"inline_query_id":"query","results":results,"is_personal":true,"cache_time":0}),
        json!(true),
    )
    .await;
    bot.answer_inline_query(InlineQueryId("query".into()), results)
        .personal(true)
        .cache_time(0)
        .send()
        .await
        .unwrap();
    server.verify().await;
}

#[tokio::test]
async fn invalid_inline_invoices_fail_before_http_even_without_markup() {
    let server = MockServer::start().await;
    let bot = client(&server);
    let content = invoice_content(vec![LabeledPrice::new("A", 1), LabeledPrice::new("B", 2)]);
    let result = InlineQueryResultArticle::new("invoice", "Invoice", content.clone());
    assert!(invalid(
        bot.answer_inline_query(InlineQueryId("query".into()), [result.into()])
            .send()
            .await
    ));
    let result = InlineQueryResultCachedPhoto::new("photo", FileId("fixture".into())).input_message_content(content);
    assert!(invalid(
        bot.answer_inline_query(InlineQueryId("query".into()), [result.into()])
            .send()
            .await
    ));
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn inline_invoice_validation_matches_direct_invoice_and_checks_special_buttons() {
    let server = MockServer::start().await;
    let bot = client(&server);
    for overrides in [
        json!({"title":""}),
        json!({"currency":"xtr"}),
        json!({"currency":"USD"}),
        json!({"max_tip_amount":5}),
        json!({"need_shipping_address":true}),
        json!({"prices":[{"label":"zero","amount":0}]}),
    ] {
        let mut value = serde_json::to_value(invoice_content(vec![LabeledPrice::new("Product", 100)])).unwrap();
        value
            .as_object_mut()
            .unwrap()
            .extend(overrides.as_object().unwrap().clone());
        let content = InputMessageContent::Invoice(serde_json::from_value(value).unwrap());
        let result = InlineQueryResultArticle::new("invoice", "Invoice", content);
        assert!(invalid(
            bot.answer_inline_query(InlineQueryId("query".into()), [result.into()])
                .send()
                .await
        ));
    }
    let content = invoice_content(vec![LabeledPrice::new("Product", 100)]);
    for markup in [
        InlineKeyboardMarkup::new([[
            InlineKeyboardButton::callback("Wrong", "wrong"),
            InlineKeyboardButton::pay("Buy"),
        ]]),
        InlineKeyboardMarkup::new([[InlineKeyboardButton::pay("Buy"), InlineKeyboardButton::pay("Again")]]),
        InlineKeyboardMarkup::new([[InlineKeyboardButton::callback_game("Play", CallbackGame {})]]),
    ] {
        let result = InlineQueryResultArticle::new("invoice", "Invoice", content.clone()).reply_markup(markup);
        assert!(invalid(
            bot.answer_inline_query(InlineQueryId("query".into()), [result.into()])
                .send()
                .await
        ));
    }
    assert!(server.received_requests().await.unwrap().is_empty());
    let result: InlineQueryResult = InlineQueryResultArticle::new("invoice", "Invoice", content).into();
    expect(
        &server,
        "answerInlineQuery",
        json!({"inline_query_id":"query","results":[result]}),
        json!(true),
    )
    .await;
    bot.answer_inline_query(InlineQueryId("query".into()), [result])
        .send()
        .await
        .unwrap();
    server.verify().await;
}
