use teloxide_core::{
    payloads::{SendMessageSetters, SendPhotoSetters},
    requests::Requester,
    types::{InputFile, KeyboardRemove, Message, MessageId, ParseMode, ReplyParameters},
};

use crate::{Chat, Result};

/// A message request, optionally sent as a photo with a caption.
#[must_use]
pub struct MessageRequest {
    chat: Chat,
    text: String,
    parse_mode: Option<ParseMode>,
    photo: Option<InputFile>,
    remove_keyboard: bool,
    reply_to: Option<MessageId>,
}

impl MessageRequest {
    pub(crate) fn new(chat: Chat, text: String, parse_mode: Option<ParseMode>) -> Self {
        Self {
            chat,
            text,
            parse_mode,
            photo: None,
            remove_keyboard: false,
            reply_to: None,
        }
    }

    pub fn parse_mode(mut self, mode: Option<ParseMode>) -> Self {
        self.parse_mode = mode;
        self
    }

    pub fn photo(mut self, photo: InputFile) -> Self {
        self.photo = Some(photo);
        self
    }

    pub fn remove_reply_keyboard(mut self) -> Self {
        self.remove_keyboard = true;
        self
    }

    pub fn reply_to(mut self, message_id: MessageId) -> Self {
        self.reply_to = Some(message_id);
        self
    }

    pub async fn send(self) -> Result<Message> {
        let bot = self.chat.client.sdk();
        let reply = self.reply_to.map(ReplyParameters::new);

        if let Some(photo) = self.photo {
            let mut request = bot.send_photo(self.chat.id, photo).caption(self.text);
            if let Some(mode) = self.parse_mode {
                request = request.parse_mode(mode);
            }
            if self.remove_keyboard {
                request = request.reply_markup(KeyboardRemove::new());
            }
            if let Some(reply) = reply {
                request = request.reply_parameters(reply);
            }
            return Ok(request.await?);
        }

        let mut request = bot.send_message(self.chat.id, self.text);
        if let Some(mode) = self.parse_mode {
            request = request.parse_mode(mode);
        }
        if self.remove_keyboard {
            request = request.reply_markup(KeyboardRemove::new());
        }
        if let Some(reply) = reply {
            request = request.reply_parameters(reply);
        }
        Ok(request.await?)
    }
}
