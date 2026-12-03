use laravel_telegraph::{Button, CallbackData, Keyboard, ReplyButton, ReplyKeyboard};
use serde_json::json;

#[test]
fn legacy_callback_codec_preserves_order_and_php_trim() {
    let data = CallbackData::new(" subscribe ")
        .unwrap()
        .param(" id ", 42)
        .unwrap()
        .param("name", " Вася ")
        .unwrap();
    assert_eq!(data.encode(), "action:subscribe;id:42;name:Вася");
    assert_eq!(CallbackData::decode(&data.encode()).unwrap(), data);
    assert_eq!(data.action(), "subscribe");
    assert_eq!(data.get("id"), Some("42"));
    assert_eq!(
        CallbackData::decode("id:42;action:subscribe").unwrap().encode(),
        "id:42;action:subscribe"
    );
    for invalid in [
        "",
        "id:42",
        "action:",
        "action:a;action:b",
        "action:a;x:1;x:2",
        "action:a;x:v:z",
        "action:a;",
        "action:a;;x:1",
        "action:a;:x",
        "action:a;x",
    ] {
        assert!(CallbackData::decode(invalid).is_err(), "{invalid}");
    }
    assert!(data.clone().param("id", "3").is_err());
    assert!(data.param("q", "x;y").is_err());
    assert!(CallbackData::new("a".repeat(57)).is_ok());
    assert!(CallbackData::new("a".repeat(58)).is_err());
    assert!(CallbackData::new("я".repeat(28)).is_ok());
    assert!(CallbackData::new("я".repeat(29)).is_err());
}

#[test]
fn native_inline_layout_and_button_types() {
    let a = Button::action("Subscribe", "subscribe")
        .unwrap()
        .param("id", 42)
        .unwrap();
    let b = Button::url("Site", "https://example.com".parse().unwrap()).unwrap();
    let k = Keyboard::new()
        .row([a.clone(), b.clone()])
        .unwrap()
        .row([Button::raw_callback("Raw", "opaque").unwrap()])
        .unwrap();
    assert_eq!(
        serde_json::to_value(k.build().unwrap()).unwrap(),
        json!({
            "inline_keyboard":[[{"text":"Subscribe","callback_data":"action:subscribe;id:42"},{"text":"Site","url":"https://example.com/"}],[{"text":"Raw","callback_data":"opaque"}]]
        })
    );
    assert_eq!(k.find("Site").unwrap().label(), "Site");
    assert_eq!(
        k.clone()
            .delete("Site")
            .flatten()
            .build()
            .unwrap()
            .inline_keyboard
            .len(),
        2
    );
    assert_eq!(
        k.clone()
            .replace("Site", a.clone())
            .right_to_left(true)
            .build()
            .unwrap()
            .inline_keyboard[0][0]
            .text,
        "Subscribe"
    );
    assert_eq!(k.clone().chunk(2).unwrap().build().unwrap().inline_keyboard.len(), 2);
    let native = k.clone().build().unwrap();
    assert_eq!(Keyboard::from_markup(native.clone()).unwrap().build().unwrap(), native);
    assert!(Keyboard::new().row(Vec::<Button>::new()).is_err());
    assert!(Button::raw_callback("Bad", "").is_err());
    assert!(Button::raw_callback("Bad", "я".repeat(33)).is_err());
    assert!(Button::action("", "a").is_err());
    assert!(Button::web_app("App", "http://example.com".parse().unwrap()).is_err());
    assert!(Button::copy_text("Copy", "x".repeat(257)).is_err());
}

#[test]
fn reply_keyboard_layout_options_and_round_trip() {
    let keyboard = ReplyKeyboard::new()
        .row([
            ReplyButton::contact("Phone").unwrap(),
            ReplyButton::location("Location").unwrap(),
        ])
        .unwrap()
        .row([ReplyButton::quiz("Quiz").unwrap(), ReplyButton::poll("Poll").unwrap()])
        .unwrap()
        .persistent(true)
        .resize(true)
        .one_time(true)
        .selective(true)
        .placeholder("Choose")
        .unwrap()
        .right_to_left(true);
    let markup = keyboard.build().unwrap();
    assert_eq!(
        serde_json::to_value(&markup).unwrap(),
        json!({
            "keyboard":[[{"text":"Location","request_location":true},{"text":"Phone","request_contact":true}],
                [{"text":"Poll","request_poll":{"type":"regular"}},{"text":"Quiz","request_poll":{"type":"quiz"}}]],
            "is_persistent":true,"resize_keyboard":true,"one_time_keyboard":true,"selective":true,"input_field_placeholder":"Choose"
        })
    );
    assert_eq!(
        ReplyKeyboard::from_markup(markup.clone()).unwrap().build().unwrap(),
        markup
    );
    assert!(ReplyKeyboard::new().placeholder("я".repeat(65)).is_err());
    assert!(ReplyButton::text("  ").is_err());
    let x = ReplyButton::text("same").unwrap();
    let k = ReplyKeyboard::new().row([x.clone(), x]).unwrap().delete("same");
    assert!(k.is_empty());
    assert!(k.build().is_err());
}

#[test]
fn additional_inline_button_kinds_and_weighted_layout() {
    use laravel_telegraph::LoginUrl;
    let url = "https://example.com".parse().unwrap();
    let login = LoginUrl {
        url,
        forward_text: Some("Forward".into()),
        bot_username: None,
        request_write_access: Some(false),
    };
    let kb = Keyboard::new().buttons([
        Button::login_url("Login", login).unwrap().width(50).unwrap(),
        Button::switch_inline_query("Search", "").unwrap().width(50).unwrap(),
        Button::switch_inline_query_current_chat("Here", "q")
            .unwrap()
            .width(50)
            .unwrap(),
        Button::copy_text("Copy", "text").unwrap().width(50).unwrap(),
        Button::web_app("Open", "https://example.com".parse().unwrap()).unwrap(),
    ]);
    let value = serde_json::to_value(kb.build().unwrap()).unwrap();
    assert_eq!(
        value,
        json!({"inline_keyboard":[
            [{"text":"Login","login_url":{"url":"https://example.com/","forward_text":"Forward","request_write_access":false}},
             {"text":"Search","switch_inline_query":""}],
            [{"text":"Here","switch_inline_query_current_chat":"q"},{"text":"Copy","copy_text":{"text":"text"}}],
            [{"text":"Open","web_app":{"url":"https://example.com/"}}]
        ]})
    );
    assert!(Button::url("Invalid", "javascript:alert(1)".parse().unwrap()).is_err());
    assert!(Button::raw_callback("A", "a").unwrap().width(0).is_err());
    assert!(kb.chunk(0).is_err());
    assert_eq!(
        CallbackData::new("x").unwrap().param("empty", "").unwrap().get("empty"),
        Some("")
    );
}

#[test]
fn incremental_packing_and_replacement_width() {
    let a = Button::raw_callback("A", "a").unwrap().width(50).unwrap();
    let b = Button::raw_callback("B", "b").unwrap().width(50).unwrap();
    let c = Button::raw_callback("C", "c").unwrap().width(25).unwrap();
    let keyboard = Keyboard::new().buttons([a.clone()]).buttons([b.clone(), c.clone()]);
    let rows = |k: &Keyboard| {
        k.build()
            .unwrap()
            .inline_keyboard
            .into_iter()
            .map(|r| r.into_iter().map(|b| b.text).collect::<Vec<_>>())
            .collect::<Vec<_>>()
    };
    assert_eq!(rows(&keyboard), vec![vec!["A", "B"], vec!["C"]]);
    let replacement = Button::raw_callback("X", "x").unwrap();
    assert_eq!(
        rows(&keyboard.clone().replace("A", replacement.clone())),
        vec![vec!["X", "B"], vec!["C"]]
    );
    assert_eq!(
        rows(&keyboard.clone().replace("A", replacement.width(25).unwrap())),
        vec![vec!["X", "B", "C"]]
    );
    assert_eq!(rows(&keyboard.delete("A")), vec![vec!["B", "C"]]);
    let explicit = Keyboard::new()
        .row([a.clone(), b.clone()])
        .unwrap()
        .buttons([c.clone()]);
    assert_eq!(rows(&explicit), vec![vec!["A", "B"], vec!["C"]]);
    let explicit = explicit.replace("A", Button::raw_callback("X", "x").unwrap().width(100).unwrap());
    assert_eq!(rows(&explicit), vec![vec!["X"], vec!["B"], vec!["C"]]);
    let reply = ReplyKeyboard::new()
        .buttons([ReplyButton::text("A").unwrap().width(50).unwrap()])
        .buttons([ReplyButton::text("B").unwrap().width(50).unwrap()]);
    assert_eq!(reply.build().unwrap().keyboard.len(), 1);
    let reply = reply.replace("A", ReplyButton::text("X").unwrap());
    assert_eq!(reply.build().unwrap().keyboard.len(), 1);
    let reply = reply.replace("X", ReplyButton::text("Y").unwrap().width(100).unwrap());
    assert_eq!(reply.build().unwrap().keyboard.len(), 2);
}
