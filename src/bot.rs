use crate::{Chat, InvalidRequest, PendingRequest, Telegraph};
use std::collections::HashSet;
use teloxide_core::{
    payloads::*,
    requests::{HasPayload, JsonRequest, Requester},
    types::*,
};

fn command_options(scope: Option<&BotCommandScope>, language: Option<&str>) -> Result<(), InvalidRequest> {
    if language.is_some_and(|s| !s.is_empty() && (s.len() != 2 || !s.bytes().all(|b| b.is_ascii_lowercase()))) {
        return Err(InvalidRequest::new(
            "Command language must be empty or a lowercase two-letter code",
        ));
    }
    if let Some(BotCommandScope::ChatMember { user_id, .. }) = scope
        && user_id.0 == 0
    {
        return Err(InvalidRequest::new("Command scope requires a positive user ID"));
    }
    let chat = match scope {
        Some(
            BotCommandScope::Chat { chat_id }
            | BotCommandScope::ChatAdministrators { chat_id }
            | BotCommandScope::ChatMember { chat_id, .. },
        ) => Some(chat_id),
        _ => None,
    };
    if let Some(chat) = chat {
        match chat {
            Recipient::Id(id) => {
                if id.0 == 0
                    || (id.0 > 0
                        && matches!(
                            scope,
                            Some(BotCommandScope::ChatAdministrators { .. } | BotCommandScope::ChatMember { .. })
                        ))
                {
                    return Err(InvalidRequest::new("Invalid chat ID for command scope"));
                }
            }
            Recipient::ChannelUsername(name) => {
                if !name.strip_prefix('@').is_some_and(|name| {
                    !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                }) {
                    return Err(InvalidRequest::new("Invalid command scope username"));
                }
            }
        }
    }
    Ok(())
}

fn menu_options(chat_id: Option<ChatId>, button: Option<&MenuButton>) -> Result<(), InvalidRequest> {
    if chat_id.is_some_and(|id| id.0 <= 0) {
        return Err(InvalidRequest::new("Menu button requires a private chat ID"));
    }
    if let Some(MenuButton::WebApp { text, web_app }) = button
        && (text.trim().is_empty() || web_app.url.scheme() != "https" || web_app.url.host_str().is_none())
    {
        return Err(InvalidRequest::new("Menu Web App requires nonempty text and HTTPS URL"));
    }
    Ok(())
}

impl Telegraph {
    pub fn get_me(&self) -> PendingRequest<JsonRequest<GetMe>> {
        PendingRequest::new(self.sdk().get_me())
    }

    pub fn set_commands(
        &self,
        commands: impl IntoIterator<Item = BotCommand>,
    ) -> PendingRequest<JsonRequest<SetMyCommands>> {
        PendingRequest::new(self.sdk().set_my_commands(commands)).validate_with(|req| {
            let p = req.payload_ref();
            command_options(p.scope.as_ref(), p.language_code.as_deref())?;
            if p.commands.len() > 100 {
                return Err(InvalidRequest::new("At most 100 commands may be registered"));
            }
            let mut names = HashSet::new();
            for cmd in &p.commands {
                if !crate::parse_command(&format!("/{}", cmd.command), "")
                    .is_some_and(|c| c.name == cmd.command && c.arguments.is_empty())
                    || !(1..=256).contains(&cmd.description.chars().count())
                    || !names.insert(&cmd.command)
                {
                    return Err(InvalidRequest::new("Invalid or duplicate bot command"));
                }
            }
            Ok(())
        })
    }

    pub fn get_commands(&self) -> PendingRequest<JsonRequest<GetMyCommands>> {
        PendingRequest::new(self.sdk().get_my_commands()).validate_with(|req| {
            let p = req.payload_ref();
            command_options(p.scope.as_ref(), p.language_code.as_deref())
        })
    }

    pub fn delete_commands(&self) -> PendingRequest<JsonRequest<DeleteMyCommands>> {
        PendingRequest::new(self.sdk().delete_my_commands()).validate_with(|req| {
            let p = req.payload_ref();
            command_options(p.scope.as_ref(), p.language_code.as_deref())
        })
    }

    pub fn user_profile_photos(&self, user: UserId) -> PendingRequest<JsonRequest<GetUserProfilePhotos>> {
        PendingRequest::new(self.sdk().get_user_profile_photos(user)).validate_with(|req| {
            let p = req.payload_ref();
            if p.user_id.0 == 0 || p.limit.is_some_and(|n| !(1..=100).contains(&n)) {
                return Err(InvalidRequest::new("Invalid profile photo user ID or pagination limit"));
            }
            Ok(())
        })
    }

    pub fn get_menu_button(&self) -> PendingRequest<JsonRequest<GetChatMenuButton>> {
        PendingRequest::new(self.sdk().get_chat_menu_button())
    }

    pub fn set_menu(&self, button: MenuButton) -> PendingRequest<JsonRequest<SetChatMenuButton>> {
        PendingRequest::new(self.sdk().set_chat_menu_button().menu_button(button)).validate_with(|req| {
            let p = req.payload_ref();
            menu_options(p.chat_id, p.menu_button.as_ref())
        })
    }
}

impl Chat {
    pub fn info(&self) -> PendingRequest<JsonRequest<GetChat>> {
        PendingRequest::new(self.client.sdk().get_chat(self.id))
    }

    pub fn member_count(&self) -> PendingRequest<JsonRequest<GetChatMemberCount>> {
        PendingRequest::new(self.client.sdk().get_chat_member_count(self.id))
    }

    pub fn get_menu_button(&self) -> PendingRequest<JsonRequest<GetChatMenuButton>> {
        PendingRequest::new(self.client.sdk().get_chat_menu_button().chat_id(self.id))
            .validate_with(|req| menu_options(req.payload_ref().chat_id, None))
    }

    pub fn set_menu(&self, button: MenuButton) -> PendingRequest<JsonRequest<SetChatMenuButton>> {
        PendingRequest::new(
            self.client
                .sdk()
                .set_chat_menu_button()
                .chat_id(self.id)
                .menu_button(button),
        )
        .validate_with(|req| {
            let p = req.payload_ref();
            menu_options(p.chat_id, p.menu_button.as_ref())
        })
    }
}
