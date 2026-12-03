use laravel_telegraph::telegram_types::*;
use laravel_telegraph::{ChatId, MessageId, OperationError, Telegraph, ThreadId};
use serde_json::{Value, json};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_json, method, path_regex},
};

fn client(server: &MockServer) -> Telegraph {
    Telegraph::from_bot(teloxide_core::Bot::new("123:FIXTURE").set_api_url(server.uri().parse().unwrap()))
}
async fn expect(server: &MockServer, endpoint: &str, body: Value, result: Value) {
    Mock::given(method("POST"))
        .and(path_regex(format!("(?i)/bot123:FIXTURE/{endpoint}$")))
        .and(body_json(body))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok":true,"result":result})))
        .expect(1)
        .mount(server)
        .await;
}
fn user() -> Value {
    json!({"id":123,"is_bot":false,"first_name":"User"})
}
fn invite() -> Value {
    json!({"invite_link":"https://t.me/+fixture","creator":user(),"creates_join_request":false,"is_primary":false,"is_revoked":false})
}
fn invalid<T>(result: Result<T, OperationError>) -> bool {
    matches!(result, Err(OperationError::Invalid(_)))
}

#[tokio::test]
async fn bot_commands_info_profiles_and_menu_wire() {
    let server = MockServer::start().await;
    let bot = client(&server);
    let chat = bot.chat(ChatId(123));
    let scope = BotCommandScope::Chat {
        chat_id: ChatId(-123).into(),
    };
    let commands = [BotCommand::new("start", "Start")];
    let command_json = json!([{"command":"start","description":"Start"}]);
    expect(&server,"getMe",json!({}),json!({"id":123,"is_bot":true,"first_name":"Bot","username":"fixture_bot","can_join_groups":true,"can_read_all_group_messages":false,"supports_inline_queries":false,"can_connect_to_business":false,"has_main_web_app":false})).await;
    expect(
        &server,
        "setMyCommands",
        json!({"commands":command_json,"scope":{"type":"chat","chat_id":-123},"language_code":"en"}),
        json!(true),
    )
    .await;
    expect(
        &server,
        "getMyCommands",
        json!({"scope":{"type":"chat","chat_id":-123},"language_code":"en"}),
        command_json,
    )
    .await;
    expect(&server, "deleteMyCommands", json!({}), json!(true)).await;
    expect(&server, "getChatMemberCount", json!({"chat_id":123}), json!(7)).await;
    expect(
        &server,
        "getUserProfilePhotos",
        json!({"user_id":123,"offset":5,"limit":100}),
        json!({"total_count":0,"photos":[]}),
    )
    .await;
    expect(&server, "getChatMenuButton", json!({}), json!({"type":"commands"})).await;
    expect(
        &server,
        "getChatMenuButton",
        json!({"chat_id":123}),
        json!({"type":"default"}),
    )
    .await;
    expect(
        &server,
        "setChatMenuButton",
        json!({"menu_button":{"type":"commands"}}),
        json!(true),
    )
    .await;
    expect(
        &server,
        "setChatMenuButton",
        json!({"chat_id":123,"menu_button":{"type":"default"}}),
        json!(true),
    )
    .await;
    assert_eq!(bot.get_me().send().await.unwrap().username(), "fixture_bot");
    bot.set_commands(commands.clone())
        .scope(scope.clone())
        .language_code("en")
        .send()
        .await
        .unwrap();
    assert_eq!(
        bot.get_commands()
            .scope(scope)
            .language_code("en")
            .send()
            .await
            .unwrap(),
        commands
    );
    bot.delete_commands().send().await.unwrap();
    assert_eq!(chat.member_count().send().await.unwrap(), 7);
    assert_eq!(
        bot.user_profile_photos(UserId(123))
            .offset(5)
            .limit(100)
            .send()
            .await
            .unwrap()
            .total_count,
        0
    );
    assert_eq!(bot.get_menu_button().send().await.unwrap(), MenuButton::Commands);
    assert_eq!(chat.get_menu_button().send().await.unwrap(), MenuButton::Default);
    bot.set_menu(MenuButton::Commands).send().await.unwrap();
    chat.set_menu(MenuButton::Default).send().await.unwrap();
}

#[tokio::test]
async fn management_invalid_arguments_do_not_reach_transport() {
    let server = MockServer::start().await;
    let bot = client(&server);
    let chat = bot.chat(ChatId(-123));
    for cmd in [
        BotCommand::new("bad name", "Description"),
        BotCommand::new("UPPER", "Desc"),
        BotCommand::new("a".repeat(33), "Desc"),
        BotCommand::new("ok", ""),
        BotCommand::new("ok", "я".repeat(257)),
    ] {
        assert!(invalid(bot.set_commands([cmd]).send().await));
    }
    assert!(invalid(
        bot.set_commands([BotCommand::new("ok", "x"), BotCommand::new("ok", "y")])
            .send()
            .await
    ));
    assert!(invalid(bot.get_commands().language_code("eng").send().await));
    assert!(invalid(bot.user_profile_photos(UserId(0)).send().await));
    assert!(invalid(bot.user_profile_photos(UserId(1)).limit(0).send().await));
    assert!(invalid(chat.get_menu_button().send().await));
    assert!(invalid(
        bot.set_menu(MenuButton::WebApp {
            text: "App".into(),
            web_app: WebAppInfo {
                url: "http://example.com".parse().unwrap()
            }
        })
        .send()
        .await
    ));
    assert!(invalid(chat.set_title("").send().await));
    assert!(invalid(chat.set_description("я".repeat(256)).send().await));
    assert!(invalid(chat.create_forum_topic("").send().await));
    assert!(invalid(
        chat.create_forum_topic("topic")
            .icon_color(Rgb::from_u32(0))
            .send()
            .await
    ));
    assert!(invalid(
        chat.edit_forum_topic(ThreadId(MessageId(0))).name("topic").send().await
    ));
    assert!(invalid(
        chat.set_reaction(MessageId(7), [ReactionType::Paid]).send().await
    ));
    assert!(invalid(
        chat.set_reaction(
            MessageId(7),
            [
                ReactionType::Emoji { emoji: "👍".into() },
                ReactionType::Emoji { emoji: "🔥".into() }
            ]
        )
        .send()
        .await
    ));
    assert!(invalid(
        chat.create_invite_link()
            .member_limit(2)
            .creates_join_request(true)
            .send()
            .await
    ));
    assert!(invalid(
        chat.edit_invite_link("https://t.me/+fixture")
            .creates_join_request(true)
            .member_limit(2)
            .send()
            .await
    ));
    assert!(invalid(chat.create_invite_link().member_limit(100000).send().await));
    assert!(invalid(chat.create_invite_link().name("я".repeat(33)).send().await));
    assert!(invalid(chat.revoke_invite_link("").send().await));
    assert!(invalid(chat.ban_member(UserId(0)).send().await));
    assert!(invalid(chat.ban_member(UserId(123)).until(1).unwrap().send().await));
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn chat_settings_reactions_and_topics_wire() {
    let server = MockServer::start().await;
    let chat = client(&server).chat(ChatId(-123));
    let thread = ThreadId(MessageId(7));
    expect(
        &server,
        "setChatTitle",
        json!({"chat_id":-123,"title":"Group"}),
        json!(true),
    )
    .await;
    expect(
        &server,
        "setChatDescription",
        json!({"chat_id":-123,"description":""}),
        json!(true),
    )
    .await;
    expect(&server, "leaveChat", json!({"chat_id":-123}), json!(true)).await;
    expect(
        &server,
        "setMessageReaction",
        json!({"chat_id":-123,"message_id":7,"reaction":[{"type":"emoji","emoji":"👍"}],"is_big":false}),
        json!(true),
    )
    .await;
    expect(
        &server,
        "setMessageReaction",
        json!({"chat_id":-123,"message_id":7,"reaction":[{"type":"custom_emoji","custom_emoji_id":"123"}]}),
        json!(true),
    )
    .await;
    expect(
        &server,
        "setMessageReaction",
        json!({"chat_id":-123,"message_id":7,"reaction":[]}),
        json!(true),
    )
    .await;
    expect(
        &server,
        "createForumTopic",
        json!({"chat_id":-123,"name":"Topic","icon_color":7322096}),
        json!({"message_thread_id":7,"name":"Topic","icon_color":7322096}),
    )
    .await;
    expect(
        &server,
        "editForumTopic",
        json!({"chat_id":-123,"message_thread_id":7,"name":"New","icon_custom_emoji_id":""}),
        json!(true),
    )
    .await;
    for ep in ["closeForumTopic", "reopenForumTopic", "deleteForumTopic"] {
        expect(&server, ep, json!({"chat_id":-123,"message_thread_id":7}), json!(true)).await;
    }
    Mock::given(method("POST"))
        .and(path_regex("(?i)/bot123:FIXTURE/setchatphoto$"))
        .and(|r: &wiremock::Request| {
            let b = String::from_utf8_lossy(&r.body);
            b.contains("name=\"chat_id\"") && b.contains("-123") && b.contains("filename=\"photo.png\"")
        })
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok":true,"result":true})))
        .expect(1)
        .mount(&server)
        .await;
    chat.set_title("Group").send().await.unwrap();
    chat.set_description("").send().await.unwrap();
    chat.set_photo_file("tests/fixtures/attachments/photo.png")
        .unwrap()
        .send()
        .await
        .unwrap();
    chat.react_with_emoji(MessageId(7), "👍")
        .is_big(false)
        .send()
        .await
        .unwrap();
    chat.react_with_custom_emoji(MessageId(7), CustomEmojiId("123".into()))
        .send()
        .await
        .unwrap();
    chat.set_reaction(MessageId(7), []).send().await.unwrap();
    assert_eq!(
        chat.create_forum_topic("Topic")
            .icon_color(Rgb::from_u32(7322096))
            .send()
            .await
            .unwrap()
            .thread_id,
        thread
    );
    chat.edit_forum_topic(thread)
        .name("New")
        .icon_custom_emoji_id(CustomEmojiId(String::new()))
        .send()
        .await
        .unwrap();
    chat.close_forum_topic(thread).send().await.unwrap();
    chat.reopen_forum_topic(thread).send().await.unwrap();
    chat.delete_forum_topic(thread).send().await.unwrap();
    chat.leave().send().await.unwrap();
}

#[tokio::test]
async fn invitations_wire_and_native_result() {
    let server = MockServer::start().await;
    let chat = client(&server).chat(ChatId(-123));
    let link = "https://t.me/+fixture";
    expect(&server, "exportChatInviteLink", json!({"chat_id":-123}), json!(link)).await;
    expect(
        &server,
        "createChatInviteLink",
        json!({"chat_id":-123,"name":"Invite","expire_date":2000000000,"member_limit":5,"creates_join_request":false}),
        invite(),
    )
    .await;
    expect(
        &server,
        "editChatInviteLink",
        json!({"chat_id":-123,"invite_link":link,"name":"","creates_join_request":true}),
        invite(),
    )
    .await;
    expect(
        &server,
        "revokeChatInviteLink",
        json!({"chat_id":-123,"invite_link":link}),
        invite(),
    )
    .await;
    assert_eq!(chat.export_invite_link().send().await.unwrap(), link);
    assert_eq!(
        chat.create_invite_link()
            .name("Invite")
            .expire_at(2000000000)
            .unwrap()
            .member_limit(5)
            .creates_join_request(false)
            .send()
            .await
            .unwrap()
            .invite_link,
        link
    );
    chat.edit_invite_link(link)
        .name("")
        .creates_join_request(true)
        .send()
        .await
        .unwrap();
    chat.revoke_invite_link(link).send().await.unwrap();
}

#[tokio::test]
async fn members_admin_and_permission_wire() {
    let server = MockServer::start().await;
    let chat = client(&server).chat(ChatId(-123));
    let u = UserId(123);
    let base = json!({"chat_id":-123,"user_id":123});
    let member = json!({"status":"member","user":user()});
    Mock::given(method("POST"))
        .and(path_regex("(?i)/bot123:FIXTURE/getchatmember$"))
        .and(body_json(base.clone()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok":true,"result":member})))
        .expect(2)
        .mount(&server)
        .await;
    expect(&server, "getChatAdministrators", json!({"chat_id":-123}), json!([])).await;
    let until = (std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
        + 3600) as u32;
    expect(
        &server,
        "banChatMember",
        json!({"chat_id":-123,"user_id":123,"until_date":until,"revoke_messages":false}),
        json!(true),
    )
    .await;
    expect(
        &server,
        "unbanChatMember",
        json!({"chat_id":-123,"user_id":123,"only_if_banned":true}),
        json!(true),
    )
    .await;
    expect(&server,"restrictChatMember",json!({"chat_id":-123,"user_id":123,"permissions":{"can_send_messages":true,"can_manage_topics":false},"use_independent_chat_permissions":true,"until_date":until}),json!(true)).await;
    expect(
        &server,
        "setChatPermissions",
        json!({"chat_id":-123,"permissions":{"can_manage_topics":false},"use_independent_chat_permissions":true}),
        json!(true),
    )
    .await;
    expect(
        &server,
        "promoteChatMember",
        json!({"chat_id":-123,"user_id":123,"can_delete_messages":true,"can_invite_users":false}),
        json!(true),
    )
    .await;
    let mut demote = base.clone();
    for field in [
        "is_anonymous",
        "can_manage_chat",
        "can_post_messages",
        "can_edit_messages",
        "can_delete_messages",
        "can_post_stories",
        "can_edit_stories",
        "can_delete_stories",
        "can_manage_video_chats",
        "can_restrict_members",
        "can_promote_members",
        "can_change_info",
        "can_invite_users",
        "can_pin_messages",
        "can_manage_topics",
    ] {
        demote[field] = json!(false);
    }
    expect(&server, "promoteChatMember", demote, json!(true)).await;
    expect(&server, "approveChatJoinRequest", base.clone(), json!(true)).await;
    expect(&server, "declineChatJoinRequest", base, json!(true)).await;
    assert_eq!(chat.member(u).send().await.unwrap().user.id, u);
    assert!(chat.administrators().send().await.unwrap().is_empty());
    chat.ban_member(u)
        .until(until)
        .unwrap()
        .revoke_messages(false)
        .send()
        .await
        .unwrap();
    chat.unban_member(u).send().await.unwrap();
    chat.restrict_member(u, ChatPermissions::SEND_MESSAGES)
        .until(until)
        .unwrap()
        .send()
        .await
        .unwrap();
    chat.set_permissions(ChatPermissions::empty()).send().await.unwrap();
    chat.promote_member(u)
        .can_delete_messages(true)
        .can_invite_users(false)
        .send()
        .await
        .unwrap();
    chat.demote_member(u).await.unwrap();
    chat.approve_join_request(u).send().await.unwrap();
    chat.decline_join_request(u).send().await.unwrap();
}

#[tokio::test]
async fn chat_info_and_secret_safe_errors() {
    let server = MockServer::start().await;
    let chat = client(&server).chat(ChatId(-123));
    expect(&server,"getChat",json!({"chat_id":-123}),json!({"id":-123,"type":"group","title":"Group",
        "accepted_gift_types":{"unlimited_gifts":false,"limited_gifts":false,"unique_gifts":false,"premium_subscription":false},
        "max_reaction_count":1})).await;
    let info = chat.info().send().await.unwrap();
    assert_eq!(info.id, ChatId(-123));
    assert_eq!(info.title(), Some("Group"));
    let link = "https://t.me/+private-fixture-link";
    Mock::given(method("POST"))
        .and(path_regex("(?i)/bot123:FIXTURE/revokechatinvitelink$"))
        .and(body_json(json!({"chat_id":-123,"invite_link":link})))
        .respond_with(ResponseTemplate::new(400).set_body_json(
            json!({"ok":false,"error_code":400,"description":format!("Bad Request: invalid invite {link}")}),
        ))
        .expect(1)
        .mount(&server)
        .await;
    let err = chat.revoke_invite_link(link).send().await.unwrap_err();
    assert!(matches!(err, OperationError::Telegram(_)));
    assert!(!format!("{err:?} {err}").contains(link));
}

#[tokio::test]
async fn delete_photo_recovers_only_exact_boolean_success() {
    use laravel_telegraph::Error;
    for (response, succeeds) in [
        (r#"{"ok":true,"result":true}"#, true),
        (r#"{"ok":true,"result":false}"#, false),
        (r#"{"ok":true,"result":"true"}"#, false),
        (r#"{"ok":true,"result":false,"result":true}"#, false),
        (r#"{"ok":false,"result":true}"#, false),
        (r#"{"ok":true}"#, false),
    ] {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path_regex("(?i)/bot123:FIXTURE/deletechatphoto$"))
            .and(body_json(json!({"chat_id":-123})))
            .respond_with(ResponseTemplate::new(200).set_body_raw(response, "application/json"))
            .expect(1)
            .mount(&server)
            .await;
        let result = client(&server).chat(ChatId(-123)).delete_photo().await;
        if succeeds {
            result.unwrap();
        } else {
            assert!(matches!(result, Err(OperationError::Telegram(Error::InvalidResponse))));
        }
        server.verify().await;
    }
}

#[tokio::test]
async fn demote_requires_confirmed_non_administrator_status() {
    for (member, success) in [
        (json!({"status":"creator","user":user(),"is_anonymous":false}), false),
        (
            json!({"status":"member","user":{"id":456,"is_bot":false,"first_name":"Wrong"}}),
            false,
        ),
        (json!({"status":"member","user":user()}), true),
    ] {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path_regex("(?i)/bot123:FIXTURE/promotechatmember$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok":true,"result":true})))
            .expect(1)
            .mount(&server)
            .await;
        expect(&server, "getChatMember", json!({"chat_id":-123,"user_id":123}), member).await;
        assert_eq!(
            client(&server)
                .chat(ChatId(-123))
                .demote_member(UserId(123))
                .await
                .is_ok(),
            success
        );
    }
}

#[tokio::test]
async fn scope_rejects_private_admin_and_invalid_recipients() {
    let server = MockServer::start().await;
    let bot = client(&server);
    for scope in [
        BotCommandScope::ChatAdministrators {
            chat_id: ChatId(123).into(),
        },
        BotCommandScope::ChatMember {
            chat_id: ChatId(123).into(),
            user_id: UserId(123),
        },
        BotCommandScope::Chat {
            chat_id: Recipient::ChannelUsername(String::new()),
        },
        BotCommandScope::Chat {
            chat_id: Recipient::ChannelUsername("invalid".into()),
        },
    ] {
        assert!(invalid(bot.get_commands().scope(scope.clone()).send().await));
        assert!(invalid(bot.delete_commands().scope(scope.clone()).send().await));
        assert!(invalid(bot.set_commands([]).scope(scope).send().await));
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn invite_expiry_can_be_cleared_explicitly() {
    let server = MockServer::start().await;
    let link = "https://t.me/+fixture";
    expect(
        &server,
        "editChatInviteLink",
        json!({"chat_id":-123,"invite_link":link,"expire_date":0}),
        invite(),
    )
    .await;
    client(&server)
        .chat(ChatId(-123))
        .edit_invite_link(link)
        .expire_at(0)
        .unwrap()
        .send()
        .await
        .unwrap();
}

#[tokio::test]
async fn management_boundary_options_and_explicit_false() {
    let server = MockServer::start().await;
    let bot = client(&server);
    let chat = bot.chat(ChatId(-123));
    assert!(invalid(
        bot.set_commands((0..101).map(|i| BotCommand::new(format!("cmd{i}"), "Valid")))
            .send()
            .await
    ));
    assert!(invalid(
        bot.get_commands()
            .scope(BotCommandScope::ChatMember {
                chat_id: ChatId(-123).into(),
                user_id: UserId(0)
            })
            .send()
            .await
    ));
    assert!(invalid(bot.user_profile_photos(UserId(1)).limit(101).send().await));
    assert!(invalid(chat.set_title("я".repeat(129)).send().await));
    assert!(invalid(chat.create_forum_topic("я".repeat(129)).send().await));
    assert!(invalid(chat.close_forum_topic(ThreadId(MessageId(-1))).send().await));
    assert!(invalid(chat.create_invite_link().member_limit(0).send().await));
    assert!(chat.create_invite_link().expire_at(0).is_err());
    assert!(
        chat.restrict_member(UserId(123), ChatPermissions::empty())
            .until(0)
            .is_err()
    );
    assert!(invalid(
        chat.restrict_member(UserId(123), ChatPermissions::empty())
            .until(u32::MAX)
            .unwrap()
            .send()
            .await
    ));
    assert!(chat.set_photo_file("tests/fixtures/attachments/narrow.png").is_err());
    assert!(server.received_requests().await.unwrap().is_empty());
    expect(
        &server,
        "setMyCommands",
        json!({"commands":[],"language_code":""}),
        json!(true),
    )
    .await;
    expect(
        &server,
        "setChatTitle",
        json!({"chat_id":-123,"title":"я".repeat(128)}),
        json!(true),
    )
    .await;
    expect(
        &server,
        "setChatDescription",
        json!({"chat_id":-123,"description":"я".repeat(255)}),
        json!(true),
    )
    .await;
    expect(
        &server,
        "createChatInviteLink",
        json!({"chat_id":-123,"member_limit":99999,"creates_join_request":false}),
        invite(),
    )
    .await;
    expect(
        &server,
        "unbanChatMember",
        json!({"chat_id":-123,"user_id":123,"only_if_banned":false}),
        json!(true),
    )
    .await;
    expect(
        &server,
        "banChatMember",
        json!({"chat_id":-123,"user_id":123,"revoke_messages":true}),
        json!(true),
    )
    .await;
    expect(&server,"restrictChatMember",json!({"chat_id":-123,"user_id":123,"permissions":{"can_send_messages":true,"can_manage_topics":false},"use_independent_chat_permissions":false}),json!(true)).await;
    bot.set_commands([]).language_code("").send().await.unwrap();
    chat.set_title("я".repeat(128)).send().await.unwrap();
    chat.set_description("я".repeat(255)).send().await.unwrap();
    chat.create_invite_link()
        .member_limit(99999)
        .creates_join_request(false)
        .send()
        .await
        .unwrap();
    chat.unban_member(UserId(123))
        .only_if_banned(false)
        .send()
        .await
        .unwrap();
    chat.ban_member(UserId(123)).revoke_messages(true).send().await.unwrap();
    chat.restrict_member(UserId(123), ChatPermissions::SEND_MESSAGES)
        .use_independent_chat_permissions(false)
        .send()
        .await
        .unwrap();
}
