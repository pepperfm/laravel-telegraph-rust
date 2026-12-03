use teloxide_core::{
    payloads::{SendMessageSetters, SendPhotoSetters},
    requests::Requester,
    types::{
        BusinessConnectionId, InputFile, Message, MessageEntity, MessageId, ParseMode, ReplyMarkup, ReplyParameters,
        ThreadId,
    },
};

use crate::{Chat, Result};

/// A message request, optionally sent as a photo with a caption.
#[must_use]
pub struct MessageRequest {
    chat: Chat,
    text: String,
    parse_mode: Option<ParseMode>,
    photo: Option<InputFile>,
    markup: Option<ReplyMarkup>,
    reply: Option<ReplyParameters>,
    entities: Option<Vec<MessageEntity>>,
    silent: Option<bool>,
    protected: Option<bool>,
    thread: Option<ThreadId>,
    business: Option<BusinessConnectionId>,
}

impl MessageRequest {
    pub(crate) fn new(chat: Chat, text: String, parse_mode: Option<ParseMode>) -> Self {
        Self {
            chat,
            text,
            parse_mode,
            photo: None,
            markup: None,
            reply: None,
            entities: None,
            silent: None,
            protected: None,
            thread: None,
            business: None,
        }
    }

    pub(crate) fn with_scope(mut self, thread: Option<ThreadId>, business: Option<BusinessConnectionId>) -> Self {
        self.thread = thread;
        self.business = business;
        self
    }

    pub fn parse_mode(mut self, mode: Option<ParseMode>) -> Self {
        self.parse_mode = mode;
        self.entities = None;
        self
    }

    pub fn photo(mut self, photo: InputFile) -> Self {
        self.photo = Some(photo);
        self
    }

    pub fn remove_reply_keyboard(mut self) -> Self {
        self.markup = Some(ReplyMarkup::kb_remove());
        self
    }

    /// Select a single reply markup, replacing any previous selection.
    pub fn reply_markup(mut self, markup: impl Into<ReplyMarkup>) -> CheckedMessageRequest {
        self.markup = Some(markup.into());
        CheckedMessageRequest::new(self)
    }

    pub fn reply_to(mut self, message_id: MessageId) -> Self {
        self.reply = Some(ReplyParameters::new(message_id));
        self
    }

    /// Explicit entities replace the parse mode. Offsets are UTF-16 code units.
    pub fn entities(mut self, entities: impl IntoIterator<Item = MessageEntity>) -> Self {
        self.parse_mode = None;
        self.entities = Some(entities.into_iter().collect());
        self
    }

    /// Advanced reply parameters select a builder with local validation.
    pub fn reply_parameters(mut self, reply: ReplyParameters) -> CheckedMessageRequest {
        self.reply = Some(reply);
        CheckedMessageRequest::new(self)
    }

    pub fn disable_notification(mut self, value: bool) -> Self {
        self.silent = Some(value);
        self
    }

    pub fn silent(self) -> Self {
        self.disable_notification(true)
    }

    pub fn protect_content(mut self, value: bool) -> Self {
        self.protected = Some(value);
        self
    }

    pub fn protected(self) -> Self {
        self.protect_content(true)
    }

    pub async fn send(self) -> Result<Message> {
        let bot = self.chat.client.sdk();
        let reply = self.reply;

        if let Some(photo) = self.photo {
            let mut request = bot.send_photo(self.chat.id, photo).caption(self.text);
            if let Some(thread) = self.thread {
                request = request.message_thread_id(thread);
            }
            if let Some(business) = self.business {
                request = request.business_connection_id(business);
            }
            if let Some(mode) = self.parse_mode {
                request = request.parse_mode(mode);
            }
            if let Some(entities) = self.entities {
                request = request.caption_entities(entities);
            }
            if let Some(silent) = self.silent {
                request = request.disable_notification(silent);
            }
            if let Some(protected) = self.protected {
                request = request.protect_content(protected);
            }
            if let Some(markup) = self.markup {
                request = request.reply_markup(markup);
            }
            if let Some(reply) = reply {
                request = request.reply_parameters(reply);
            }
            return Ok(request.await?);
        }

        let mut request = bot.send_message(self.chat.id, self.text);
        if let Some(thread) = self.thread {
            request = request.message_thread_id(thread);
        }
        if let Some(business) = self.business {
            request = request.business_connection_id(business);
        }
        if let Some(mode) = self.parse_mode {
            request = request.parse_mode(mode);
        }
        if let Some(entities) = self.entities {
            request = request.entities(entities);
        }
        if let Some(silent) = self.silent {
            request = request.disable_notification(silent);
        }
        if let Some(protected) = self.protected {
            request = request.protect_content(protected);
        }
        if let Some(markup) = self.markup {
            request = request.reply_markup(markup);
        }
        if let Some(reply) = reply {
            request = request.reply_parameters(reply);
        }
        Ok(request.await?)
    }
}

/// Message composition with local validation for scoped or advanced reply requests.
#[must_use]
pub struct CheckedMessageRequest(MessageRequest);

impl CheckedMessageRequest {
    pub(crate) fn new(request: MessageRequest) -> Self {
        Self(request)
    }

    pub fn parse_mode(self, mode: Option<ParseMode>) -> Self {
        Self(self.0.parse_mode(mode))
    }
    pub fn photo(self, photo: InputFile) -> Self {
        Self(self.0.photo(photo))
    }
    pub fn remove_reply_keyboard(self) -> Self {
        Self(self.0.remove_reply_keyboard())
    }
    pub fn reply_markup(self, markup: impl Into<ReplyMarkup>) -> Self {
        self.0.reply_markup(markup)
    }

    pub fn reply_to(self, id: MessageId) -> Self {
        Self(self.0.reply_to(id))
    }
    pub fn entities(self, entities: impl IntoIterator<Item = MessageEntity>) -> Self {
        Self(self.0.entities(entities))
    }
    pub fn reply_parameters(self, reply: ReplyParameters) -> Self {
        self.0.reply_parameters(reply)
    }
    pub fn disable_notification(self, value: bool) -> Self {
        Self(self.0.disable_notification(value))
    }
    pub fn silent(self) -> Self {
        Self(self.0.silent())
    }
    pub fn protect_content(self, value: bool) -> Self {
        Self(self.0.protect_content(value))
    }
    pub fn protected(self) -> Self {
        Self(self.0.protected())
    }

    pub async fn send(self) -> crate::OperationResult<Message> {
        let business = self.0.business.is_some();
        crate::keyboard::validate_markup(self.0.markup.as_ref(), business)?;
        crate::request::validate_business_reply(business, self.0.reply.as_ref())?;
        Ok(self.0.send().await?)
    }
}
