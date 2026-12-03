use teloxide_core::{
    Bot,
    payloads::{SetChatMenuButtonSetters, SetWebhookSetters},
    requests::Requester,
    types::{ChatAction, ChatId, InputFile, MenuButton, Message, MessageId, ParseMode, WebAppInfo},
};
use url::Url;

use crate::{Error, MessageRequest, Result};

#[derive(Clone)]
pub struct Telegraph {
    bot: Bot,
    parse_mode: Option<ParseMode>,
}

impl Telegraph {
    pub fn new(token: impl Into<String>) -> Self {
        Self::from_bot(Bot::new(token))
    }

    pub fn from_bot(bot: Bot) -> Self {
        Self {
            bot,
            parse_mode: Some(ParseMode::Html),
        }
    }

    pub fn default_parse_mode(mut self, mode: Option<ParseMode>) -> Self {
        self.parse_mode = mode;
        self
    }

    /// Access the original SDK for methods not covered by this adapter.
    pub fn sdk(&self) -> &Bot {
        &self.bot
    }

    pub fn chat(&self, id: impl Into<ChatId>) -> Chat {
        Chat {
            client: self.clone(),
            id: id.into(),
        }
    }

    pub fn set_menu_button(&self) -> MenuRequest {
        MenuRequest {
            client: self.clone(),
            chat_id: None,
        }
    }

    pub async fn register_webhook(&self, url: Url, secret: &str) -> Result<()> {
        ensure_https(&url)?;
        if !crate::webhook::valid_secret(secret) {
            return Err(Error::InvalidSecret);
        }
        self.bot.set_webhook(url).secret_token(secret).await?;
        Ok(())
    }

    pub async fn delete_webhook(&self) -> Result<()> {
        self.bot.delete_webhook().await?;
        Ok(())
    }
}

#[derive(Clone)]
pub struct Chat {
    pub(crate) client: Telegraph,
    pub(crate) id: ChatId,
}

impl Chat {
    pub fn id(&self) -> ChatId {
        self.id
    }

    pub fn message(&self, text: impl Into<String>) -> MessageRequest {
        MessageRequest::new(self.clone(), text.into(), self.client.parse_mode)
    }

    pub fn html(&self, text: impl Into<String>) -> MessageRequest {
        self.message(text).parse_mode(Some(ParseMode::Html))
    }

    #[allow(deprecated)]
    pub fn markdown(&self, text: impl Into<String>) -> MessageRequest {
        self.message(text).parse_mode(Some(ParseMode::Markdown))
    }

    pub async fn delete_message(&self, id: MessageId) -> Result<()> {
        self.client.bot.delete_message(self.id, id).await?;
        Ok(())
    }

    pub async fn chat_action(&self, action: ChatAction) -> Result<()> {
        self.client.bot.send_chat_action(self.id, action).await?;
        Ok(())
    }

    pub async fn sticker(&self, sticker: InputFile) -> Result<Message> {
        Ok(self.client.bot.send_sticker(self.id, sticker).await?)
    }

    pub async fn document(&self, document: InputFile) -> Result<Message> {
        Ok(self.client.bot.send_document(self.id, document).await?)
    }

    pub fn set_menu_button(&self) -> MenuRequest {
        MenuRequest {
            client: self.client.clone(),
            chat_id: Some(self.id),
        }
    }
}

pub struct MenuRequest {
    client: Telegraph,
    chat_id: Option<ChatId>,
}

impl MenuRequest {
    pub async fn web_app(self, text: impl Into<String>, url: Url) -> Result<()> {
        ensure_https(&url)?;
        let button = MenuButton::WebApp {
            text: text.into(),
            web_app: WebAppInfo { url },
        };
        let mut request = self.client.bot.set_chat_menu_button().menu_button(button);
        if let Some(chat_id) = self.chat_id {
            request = request.chat_id(chat_id);
        }
        request.await?;
        Ok(())
    }
}

fn ensure_https(url: &Url) -> Result<()> {
    if url.scheme() != "https" || url.host_str().is_none() {
        return Err(Error::InvalidUrl);
    }
    Ok(())
}
