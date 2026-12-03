use laravel_telegraph::{
    ChatAction, ChatId, Error, InputFile, Message, MessageId, ParseMode, Telegraph, TelegraphBot, TelegraphChat,
    TelegraphConfig, TelegraphMessage, TelegraphRoute, TelegraphServiceProvider, WebhookContext, parse_command,
    verify_webhook_secret,
};

#[allow(dead_code)]
async fn old_api(
    bot: Telegraph,
    stored_bot: TelegraphBot,
    stored_chat: TelegraphChat,
    url: url::Url,
) -> Result<(), Error> {
    let chat = bot.clone().default_parse_mode(Some(ParseMode::Html)).chat(ChatId(123));
    let _: ChatId = chat.id();
    let _: Message = chat
        .html("<b>test</b>")
        .reply_to(MessageId(1))
        .remove_reply_keyboard()
        .send()
        .await?;
    let _: Message = chat
        .markdown("test")
        .photo(InputFile::file_id("fixture".into()))
        .send()
        .await?;
    let _: Message = chat.message("plain").parse_mode(None).send().await?;
    let _: Message = chat.document(InputFile::memory(b"fixture".to_vec())).await?;
    let _: Message = chat.sticker(InputFile::file_id("fixture".into())).await?;
    chat.delete_message(MessageId(1)).await?;
    chat.chat_action(ChatAction::Typing).await?;
    chat.set_menu_button().web_app("Open", url.clone()).await?;
    bot.set_menu_button().web_app("Open", url.clone()).await?;
    bot.register_webhook(url, "fixture-secret").await?;
    bot.delete_webhook().await?;
    let _ = bot.sdk();
    let _ = stored_bot.client().await;
    let _ = stored_chat.client().await;
    let _ = TelegraphBot::register("123:FIXTURE", Some("Fixture")).await;
    Ok(())
}

fn main() {
    let _ = Telegraph::new("123:FIXTURE");
    let _ = parse_command("/start", "fixture_bot");
    let _ = verify_webhook_secret("fixture-secret", Some("fixture-secret"));
    let mut config = TelegraphConfig::default();
    config.set_webhook_secret(1, "fixture-secret");
    let _ = TelegraphServiceProvider::new().with_webhook(|ctx: WebhookContext| async move {
        let _ = ctx.chat();
        let _ = ctx.command("fixture_bot");
        Ok(())
    });
    let _ = TelegraphRoute::StoredChat { row_id: 1 };
    let _ = TelegraphRoute::DirectChat {
        bot_id: 1,
        chat_id: 123,
    };
    let _ = TelegraphMessage::new("fixture");
}

#[allow(dead_code)]
async fn m1_api(bot: Telegraph) -> Result<(), Box<dyn std::error::Error>> {
    use laravel_telegraph::{FileId, RemoteMedia, ThreadId};
    let chat = bot.chat(ChatId(123));
    chat.markdown_v2("*fixture*").silent().protected().send().await?;
    chat.text("fixture").without_preview().send().await?;
    chat.in_thread(ThreadId(MessageId(7)))
        .forward_from(ChatId(456), MessageId(8))?
        .send()
        .await?;
    chat.document_request(InputFile::memory(b"fixture".to_vec()))
        .caption("fixture")
        .send()
        .await?;
    bot.inline_message("inline-id")
        .edit_media(RemoteMedia::photo(FileId("fixture".into())))
        .send()
        .await?;
    Ok(())
}

#[allow(dead_code)]
async fn m2_api(bot: Telegraph) -> laravel_telegraph::OperationResult<()> {
    use laravel_telegraph::{Button, CallbackData, CallbackQueryId, Keyboard, ReplyButton, ReplyKeyboard};
    let kb = Keyboard::new()
        .row([Button::action("Go", "go")?.param("id", 42)?])?
        .build()?;
    let chat = bot.chat(ChatId(123));
    chat.message("fixture").reply_markup(kb.clone()).send().await?;
    chat.replace_keyboard(MessageId(7), kb).send().await?;
    bot.inline_message("inline").delete_keyboard().send().await?;
    let reply = ReplyKeyboard::new()
        .row([ReplyButton::contact("Phone")?])?
        .resize(true)
        .build()?;
    chat.text("fixture").reply_markup(reply).send().await?;
    bot.answer_callback(CallbackQueryId("fixture".into()))
        .text("OK")
        .send()
        .await?;
    let _ = CallbackData::decode("action:go;id:42")?;
    Ok(())
}

#[allow(dead_code)]
async fn m3_api(bot: Telegraph, url: url::Url) -> Result<(), Box<dyn std::error::Error>> {
    use laravel_telegraph::{AllowedUpdate, HandlerRegistry, PreCheckoutQueryId};
    let mut registry = HandlerRegistry::new();
    registry.bot_username(41, "test_bot")?;
    registry.on_command("start", |ctx, args| async move {
        let _ = (ctx.update.id, args);
        Ok(())
    })?;
    registry.on_action("go", |ctx, data| async move {
        let _ = (ctx.chat(), data.get("id"));
        Ok(())
    })?;
    registry.on_poll(|_, poll| async move {
        let _ = poll.id;
        Ok(())
    })?;
    let _ = TelegraphServiceProvider::new().with_registry(registry);
    bot.set_webhook(url, "fixture-secret")?
        .allowed_updates([AllowedUpdate::Message])
        .send()
        .await?;
    let _ = bot.webhook_info().send().await?;
    bot.delete_webhook_request().drop_pending_updates(false).send().await?;
    let _ = bot.poll_updates().offset(1).limit(10).timeout(0).send().await?;
    bot.answer_pre_checkout(PreCheckoutQueryId("fixture".into()), true)
        .send()
        .await?;
    Ok(())
}

#[allow(dead_code)]
async fn m4_api(bot: Telegraph) -> laravel_telegraph::OperationResult<()> {
    use laravel_telegraph::telegram_types::{BotCommand, BotCommandScope, ChatPermissions, MenuButton, UserId};
    let _ = bot.get_me().send().await?;
    bot.set_commands([BotCommand::new("start", "Start")])
        .scope(BotCommandScope::Default)
        .send()
        .await?;
    bot.set_menu(MenuButton::Commands).send().await?;
    let chat = bot.chat(ChatId(-123));
    let _ = chat.info().send().await?;
    let topic = chat.create_forum_topic("Topic").send().await?;
    chat.close_forum_topic(topic.thread_id).send().await?;
    let invite = chat
        .create_invite_link()
        .name("Fixture")
        .creates_join_request(true)
        .send()
        .await?;
    chat.revoke_invite_link(invite.invite_link).send().await?;
    chat.restrict_member(UserId(123), ChatPermissions::SEND_MESSAGES)
        .send()
        .await?;
    chat.promote_member(UserId(123))
        .can_delete_messages(true)
        .send()
        .await?;
    chat.demote_member(UserId(123)).await?;
    chat.delete_photo().await?;
    Ok(())
}

// The downstream crate type-checks these public entry points without making requests.
#[allow(dead_code)]
async fn m5_m7_and_native_sdk(bot: Telegraph) -> Result<(), Box<dyn std::error::Error>> {
    use laravel_telegraph::{DownloadLimits, FileId, LabeledPrice, StateScope, UserId};
    use teloxide_core::requests::Requester;

    let _ = bot
        .download_file(FileId("fixture".into()), DownloadLimits::default())
        .await?;
    let chat = bot.chat(ChatId(123));
    let _ = chat.poll("Question", ["Yes", "No"]).quiz(0).send().await?;
    let _ = chat
        .invoice(
            "Product",
            "Description",
            "order",
            "XTR",
            [LabeledPrice::new("Product", 10)],
        )
        .send()
        .await?;
    let _ = StateScope::User {
        bot_id: 1,
        chat_id: ChatId(123),
        user_id: UserId(123),
    };
    let route = TelegraphRoute::DirectChat {
        bot_id: 1,
        chat_id: 123,
    };
    let _ = laravel::notification::to(&route)
        .queue(TelegraphMessage::new("fixture"))
        .await
        .map_err(|error| std::io::Error::other(error.to_string()))?;
    let mut config = TelegraphConfig::default();
    config.configure_http_client(|builder| builder.user_agent("fixture"));
    let _ = TelegraphServiceProvider::new().with_commands();
    // Native SDK requests stay available without an adapter wrapper.
    let _ = bot.sdk().get_my_name().await?;
    Ok(())
}
