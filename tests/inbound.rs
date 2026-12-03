use laravel_telegraph::{HandlerRegistry, TelegraphBot, UnhandledUpdate, Update, WebhookContext};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

fn context(bot_id: i64, payload: Value) -> WebhookContext {
    let update: Update = laravel_telegraph::decode_update(payload.to_string().as_bytes())
        .unwrap()
        .unwrap();
    WebhookContext {
        bot: TelegraphBot {
            id: bot_id,
            name: None,
            created_at: None,
            updated_at: None,
            __connection: Default::default(),
        },
        update,
    }
}
fn message(text: &str) -> Value {
    json!({"update_id":1,"message":{"message_id":7,"date":1700000000,
        "chat":{"id":-123,"type":"group","title":"Group"},
        "from":{"id":123,"is_bot":false,"first_name":"User"},"text":text}})
}
fn callback(data: &str) -> Value {
    json!({"update_id":2,"callback_query":{"id":"cb","from":{"id":123,"is_bot":false,"first_name":"User"},
        "inline_message_id":"inline-id","chat_instance":"instance","data":data}})
}
#[tokio::test]
async fn typed_registry_scopes_commands_and_actions_and_fallback() {
    let events = Arc::new(Mutex::new(Vec::<String>::new()));
    let mut r = HandlerRegistry::new();
    r.bot_username(41, "first_bot").unwrap();
    r.bot_username(42, "second_bot").unwrap();
    let seen = events.clone();
    r.on_command("start", move |ctx, args| {
        let seen = seen.clone();
        async move {
            assert_eq!(ctx.sender().unwrap().id.0, 123);
            assert_eq!(ctx.chat().unwrap().id.0, -123);
            seen.lock().unwrap().push(format!("cmd:{}:{args}", ctx.bot.id));
            Ok(())
        }
    })
    .unwrap();
    let seen = events.clone();
    r.on_action("subscribe", move |ctx, data| {
        let seen = seen.clone();
        async move {
            assert!(ctx.chat().is_none());
            assert_eq!(data.get("id"), Some("42"));
            seen.lock().unwrap().push(format!("action:{}", ctx.bot.id));
            Ok(())
        }
    })
    .unwrap();
    let seen = events.clone();
    r.fallback(move |ctx, reason| {
        let seen = seen.clone();
        async move {
            seen.lock().unwrap().push(format!("fallback:{}:{reason:?}", ctx.bot.id));
            Ok(())
        }
    })
    .unwrap();
    assert!(r.on_command("start", |_, _| async { Ok(()) }).is_err());
    assert!(r.on_command("bad/name", |_, _| async { Ok(()) }).is_err());
    assert!(r.on_action("bad;action", |_, _| async { Ok(()) }).is_err());
    assert!(r.on_action("subscribe", |_, _| async { Ok(()) }).is_err());
    assert!(r.bot_username(41, "other_bot").is_err());
    r.dispatch(context(41, message("/start@FIRST_bot hello world")))
        .await
        .unwrap();
    r.dispatch(context(42, message("/start@first_bot wrong")))
        .await
        .unwrap();
    r.dispatch(context(42, message("/start ok"))).await.unwrap();
    r.dispatch(context(41, callback("action:subscribe;id:42")))
        .await
        .unwrap();
    r.dispatch(context(41, callback("action:subscribe;id:42;id:1")))
        .await
        .unwrap();
    r.dispatch(context(41, callback("action:other"))).await.unwrap();
    let got = events.lock().unwrap();
    assert_eq!(got.len(), 6);
    assert_eq!(got[0], "cmd:41:hello world");
    assert_eq!(got[2], "cmd:42:ok");
    assert_eq!(got[3], "action:41");
    assert_eq!(got[4], format!("fallback:41:{:?}", UnhandledUpdate::MalformedCallback));
    assert_eq!(got[5], format!("fallback:41:{:?}", UnhandledUpdate::UnknownAction));
}
#[tokio::test]
async fn native_events_and_raw_callback_do_not_require_legacy_codec() {
    let mut r = HandlerRegistry::new();
    r.on_message(|ctx, msg| async move {
        assert_eq!(ctx.update.id.0, 1);
        assert_eq!(msg.text(), Some("plain"));
        Ok(())
    })
    .unwrap();
    r.on_callback_query(|ctx, query| async move {
        assert!(ctx.chat().is_none());
        assert_eq!(query.data.as_deref(), Some("opaque"));
        assert_eq!(query.inline_message_id.as_deref(), Some("inline-id"));
        Ok(())
    })
    .unwrap();
    assert!(r.on_message(|_, _| async { Ok(()) }).is_err());
    r.dispatch(context(41, message("plain"))).await.unwrap();
    r.dispatch(context(41, callback("opaque"))).await.unwrap();
    let mut r = HandlerRegistry::new();
    r.on_message(|_, _| async { Err(laravel::Error::msg("handler failed")) })
        .unwrap();
    assert!(r.dispatch(context(41, message("plain"))).await.is_err());
}

#[tokio::test]
async fn every_native_update_variant_dispatches_to_its_own_handler() {
    let events = Arc::new(Mutex::new(Vec::new()));
    let mut r = HandlerRegistry::new();
    macro_rules! register {
        ($($method:ident => $name:literal),+ $(,)?) => {$(
            let seen=events.clone();
            r.$method(move |ctx,_event| {let seen=seen.clone();async move {
                assert_eq!(ctx.bot.id,41);
                seen.lock().unwrap().push($name);
                Ok(())
            }}).unwrap();
        )+};
    }
    register!(
        on_message=>"message",on_edited_message=>"edited_message",
        on_channel_post=>"channel_post",on_edited_channel_post=>"edited_channel_post",
        on_business_connection=>"business_connection",on_business_message=>"business_message",
        on_edited_business_message=>"edited_business_message",on_deleted_business_messages=>"deleted_business_messages",
        on_message_reaction=>"message_reaction",on_message_reaction_count=>"message_reaction_count",
        on_inline_query=>"inline_query",on_chosen_inline_result=>"chosen_inline_result",on_callback_query=>"callback_query",
        on_shipping_query=>"shipping_query",on_pre_checkout_query=>"pre_checkout_query",on_purchased_paid_media=>"purchased_paid_media",
        on_poll=>"poll",on_poll_answer=>"poll_answer",on_my_chat_member=>"my_chat_member",on_chat_member=>"chat_member",
        on_chat_join_request=>"chat_join_request",on_chat_boost=>"chat_boost",on_removed_chat_boost=>"removed_chat_boost",
    );
    let user = json!({"id":123,"is_bot":false,"first_name":"User"});
    let chat = json!({"id":-123,"type":"supergroup","title":"Group"});
    let channel = json!({"id":-456,"type":"channel","title":"Channel"});
    let msg = message("plain")["message"].clone();
    let mut post = msg.clone();
    post["chat"] = channel.clone();
    let mut biz = msg.clone();
    biz["business_connection_id"] = json!("biz");
    let membership = json!({"chat":chat,"from":user,"date":1700000000,
        "old_chat_member":{"status":"left","user":user},
        "new_chat_member":{"status":"member","user":user}});
    let fixtures = [
        ("message", msg.clone()),
        ("edited_message", msg),
        ("channel_post", post.clone()),
        ("edited_channel_post", post),
        (
            "business_connection",
            json!({"id":"biz","user":user,"user_chat_id":123,"date":1700000000,"is_enabled":true}),
        ),
        ("business_message", biz.clone()),
        ("edited_business_message", biz),
        (
            "deleted_business_messages",
            json!({"business_connection_id":"biz","chat":chat,"message_ids":[7]}),
        ),
        (
            "message_reaction",
            json!({"chat":chat,"message_id":7,"actor_chat":channel,"date":1700000000,"old_reaction":[],"new_reaction":[{"type":"emoji","emoji":"👍"}]}),
        ),
        (
            "message_reaction_count",
            json!({"chat":chat,"message_id":7,"date":1700000000,"reactions":[]}),
        ),
        (
            "inline_query",
            json!({"id":"query","from":user,"query":"hello","offset":""}),
        ),
        (
            "chosen_inline_result",
            json!({"result_id":"result","from":user,"query":"hello","inline_message_id":"inline"}),
        ),
        ("callback_query", callback("opaque")["callback_query"].clone()),
        (
            "shipping_query",
            json!({"id":"ship","from":user,"invoice_payload":"invoice","shipping_address":{"country_code":"NL","state":"state","city":"city","street_line1":"line","street_line2":"","post_code":"123"}}),
        ),
        (
            "pre_checkout_query",
            json!({"id":"checkout","from":user,"currency":"EUR","total_amount":100,"invoice_payload":"invoice","order_info":{}}),
        ),
        (
            "purchased_paid_media",
            json!({"from":user,"paid_media_payload":"media"}),
        ),
        (
            "poll",
            json!({"id":"poll","question":"Question","options":[{"text":"A","voter_count":1},{"text":"B","voter_count":0}],"is_closed":false,"total_voter_count":1,"is_anonymous":true,"type":"regular","allows_multiple_answers":false}),
        ),
        (
            "poll_answer",
            json!({"poll_id":"poll","voter_chat":channel,"option_ids":[0]}),
        ),
        ("my_chat_member", membership.clone()),
        ("chat_member", membership),
        (
            "chat_join_request",
            json!({"chat":chat,"from":user,"user_chat_id":123,"date":1700000000}),
        ),
        (
            "chat_boost",
            json!({"chat":chat,"boost":{"boost_id":"boost","add_date":1700000000,"expiration_date":1700001000,"source":{"source":"premium","user":user}}}),
        ),
        (
            "removed_chat_boost",
            json!({"chat":chat,"boost_id":"boost","remove_date":1700000000,"source":{"source":"premium","user":user}}),
        ),
    ];
    for (i, (name, payload)) in fixtures.iter().enumerate() {
        let ctx = context(41, json!({"update_id":i+1,(*name):payload}));
        assert!(
            !matches!(ctx.update.kind, teloxide_core::types::UpdateKind::Error(_)),
            "{name}"
        );
        r.dispatch(ctx).await.unwrap();
    }
    assert_eq!(
        *events.lock().unwrap(),
        fixtures.iter().map(|(name, _)| *name).collect::<Vec<_>>()
    );
}

#[test]
fn decode_rejects_bad_envelopes_and_preserves_service_messages() {
    use laravel_telegraph::decode_update;
    use laravel_telegraph::telegram_types::UpdateKind;
    assert!(decode_update(&[0xff]).is_err());
    assert!(decode_update(br#"{"update_id":1,"future_event":{},"future_event":{}}"#).is_err());
    assert!(
        decode_update(br#"{"update_id":1,"future_event":{}}"#)
            .unwrap()
            .is_none()
    );
    let user = json!({"id":123,"is_bot":false,"first_name":"User"});
    let base = message("plain")["message"].clone();
    for (field, value) in [
        ("new_chat_members", json!([user])),
        ("left_chat_member", user),
        ("migrate_to_chat_id", json!(-100123)),
    ] {
        let mut msg = base.clone();
        msg.as_object_mut().unwrap().remove("text");
        msg[field] = value;
        let ctx = context(41, json!({"update_id":7,"message":msg}));
        let UpdateKind::Message(m) = ctx.update.kind else {
            panic!("Expected service message");
        };
        match field {
            "new_chat_members" => assert_eq!(m.new_chat_members().unwrap()[0].id.0, 123),
            "left_chat_member" => assert_eq!(m.left_chat_member().unwrap().id.0, 123),
            _ => assert_eq!(m.migrate_to_chat_id().unwrap().0, -100123),
        }
    }
}

#[tokio::test]
async fn registry_rejects_malformed_sdk_errors_even_with_fallback() {
    use laravel_telegraph::telegram_types::{UpdateId, UpdateKind};
    let mut registry = HandlerRegistry::new();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let output = seen.clone();
    registry
        .fallback(move |_, reason| {
            let output = output.clone();
            async move {
                output.lock().unwrap().push(reason);
                Ok(())
            }
        })
        .unwrap();
    let mut ctx = context(41, message("plain"));
    ctx.update = Update {
        id: UpdateId(7),
        kind: UpdateKind::Error(json!({"update_id":7,"message":{}})),
    };
    assert!(registry.dispatch(ctx).await.is_err());
    let mut ctx = context(41, message("plain"));
    ctx.update = Update {
        id: UpdateId(7),
        kind: UpdateKind::Error(json!({"update_id":8,"future_event":{}})),
    };
    assert!(registry.dispatch(ctx).await.is_err());
    let mut ctx = context(41, message("plain"));
    ctx.update = Update {
        id: UpdateId(7),
        kind: UpdateKind::Error(json!({"update_id":7,"future_event":{}})),
    };
    registry.dispatch(ctx).await.unwrap();
    assert_eq!(*seen.lock().unwrap(), [UnhandledUpdate::UnknownEvent]);
    let registry = HandlerRegistry::new();
    let mut ctx = context(41, message("plain"));
    ctx.update = Update {
        id: UpdateId(7),
        kind: UpdateKind::Error(json!({"update_id":7,"message":{}})),
    };
    assert!(registry.dispatch(ctx).await.is_err());
    let mut ctx = context(41, message("plain"));
    ctx.update = Update {
        id: UpdateId(7),
        kind: UpdateKind::Error(json!({"update_id":7,"future_event":{}})),
    };
    registry.dispatch(ctx).await.unwrap();
}

#[test]
fn sender_chat_distinguishes_anonymous_actor_from_conversation() {
    let mut msg = message("plain");
    msg["message"]["sender_chat"] = json!({"id":-456,"type":"channel","title":"Sender"});
    let ctx = context(41, msg);
    assert_eq!(ctx.chat().unwrap().id.0, -123);
    assert_eq!(ctx.sender().unwrap().id.0, 123);
    assert_eq!(ctx.sender_chat().unwrap().id.0, -456);
    let ctx = context(41, message("plain"));
    assert!(ctx.sender_chat().is_none());
    let ctx = context(
        41,
        json!({"update_id":1,"poll_answer":{"poll_id":"p","voter_chat":{"id":-456,"type":"channel","title":"Sender"},"option_ids":[0]}}),
    );
    assert!(ctx.sender().is_none());
    assert_eq!(ctx.sender_chat().unwrap().id.0, -456);
    let ctx = context(
        41,
        json!({"update_id":1,"message_reaction":{"chat":{"id":-123,"type":"group","title":"Group"},"message_id":7,"actor_chat":{"id":-456,"type":"channel","title":"Sender"},"date":1700000000,"old_reaction":[],"new_reaction":[]}}),
    );
    assert_eq!(ctx.chat().unwrap().id.0, -123);
    assert_eq!(ctx.sender_chat().unwrap().id.0, -456);
}

#[test]
fn deleted_business_rejects_duplicate_fields_before_value_conversion() {
    let decode = laravel_telegraph::decode_update;
    for raw in [
        r#"{"update_id":7,"deleted_business_messages":{"business_connection_id":"biz","chat":{"id":123,"type":"private","first_name":"T"},"message_ids":[1],"message_ids":[2]}}"#,
        r#"{"update_id":7,"deleted_business_messages":{"business_connection_id":"biz","business_connection_id":"other","chat":{"id":123,"type":"private","first_name":"T"},"message_ids":[1]}}"#,
        r#"{"update_id":7,"deleted_business_messages":{"business_connection_id":"biz","chat":{"id":123,"type":"private","first_name":"T"},"chat":{"id":456,"type":"private","first_name":"T"},"message_ids":[1]}}"#,
    ] {
        assert!(decode(raw.as_bytes()).is_err());
    }
}
