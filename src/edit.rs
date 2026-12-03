use teloxide_core::{
    payloads::*,
    requests::{JsonRequest, MultipartRequest, Requester},
    types::*,
};

use crate::{Chat, InvalidRequest, PendingRequest, ScopedChat, Telegraph};

impl Chat {
    pub fn edit(&self, id: MessageId, text: impl Into<String>) -> PendingRequest<JsonRequest<EditMessageText>> {
        let mut req = self.client.sdk().edit_message_text(self.id, id, text);
        if let Some(mode) = self.client.parse_mode {
            req = req.parse_mode(mode);
        }
        PendingRequest::new(req)
    }
    pub fn edit_caption(
        &self,
        id: MessageId,
        caption: Option<String>,
    ) -> PendingRequest<JsonRequest<EditMessageCaption>> {
        let mut req = self.client.sdk().edit_message_caption(self.id, id);
        if let Some(caption) = caption {
            req = req.caption(caption);
        }
        PendingRequest::new(req)
    }
    pub fn edit_media(&self, id: MessageId, media: InputMedia) -> PendingRequest<MultipartRequest<EditMessageMedia>> {
        PendingRequest::new(self.client.sdk().edit_message_media(self.id, id, media))
    }
}

impl ScopedChat {
    pub fn edit(
        &self,
        id: MessageId,
        text: impl Into<String>,
    ) -> Result<PendingRequest<JsonRequest<EditMessageText>>, InvalidRequest> {
        self.edit_scope()?;
        let mut req = self.chat.client.sdk().edit_message_text(self.chat.id, id, text);
        if let Some(mode) = self.chat.client.parse_mode {
            req = req.parse_mode(mode);
        }
        if let Some(business) = &self.business {
            req = req.business_connection_id(business.clone());
        }
        Ok(PendingRequest::new(req))
    }
    pub fn edit_caption(
        &self,
        id: MessageId,
        caption: Option<String>,
    ) -> Result<PendingRequest<JsonRequest<EditMessageCaption>>, InvalidRequest> {
        self.edit_scope()?;
        let mut req = self.chat.client.sdk().edit_message_caption(self.chat.id, id);
        if let Some(caption) = caption {
            req = req.caption(caption);
        }
        if let Some(business) = &self.business {
            req = req.business_connection_id(business.clone());
        }
        Ok(PendingRequest::new(req))
    }
    pub fn edit_media(
        &self,
        id: MessageId,
        media: InputMedia,
    ) -> Result<PendingRequest<MultipartRequest<EditMessageMedia>>, InvalidRequest> {
        self.edit_scope()?;
        let mut req = self.chat.client.sdk().edit_message_media(self.chat.id, id, media);
        if let Some(business) = &self.business {
            req = req.business_connection_id(business.clone());
        }
        Ok(PendingRequest::new(req))
    }
}

/// Inline messages have no chat/message ID pair.
pub struct InlineMessage {
    bot: Telegraph,
    id: String,
}

impl Telegraph {
    pub fn inline_message(&self, id: impl Into<String>) -> InlineMessage {
        InlineMessage {
            bot: self.clone(),
            id: id.into(),
        }
    }
}

impl InlineMessage {
    pub fn edit(&self, text: impl Into<String>) -> PendingRequest<JsonRequest<EditMessageTextInline>> {
        let mut req = self.bot.sdk().edit_message_text_inline(self.id.clone(), text);
        if let Some(mode) = self.bot.parse_mode {
            req = req.parse_mode(mode);
        }
        PendingRequest::new(req)
    }
    pub fn edit_caption(&self, caption: Option<String>) -> PendingRequest<JsonRequest<EditMessageCaptionInline>> {
        let mut req = self.bot.sdk().edit_message_caption_inline(self.id.clone());
        if let Some(caption) = caption {
            req = req.caption(caption);
        }
        PendingRequest::new(req)
    }
    pub fn edit_media(&self, media: RemoteMedia) -> PendingRequest<MultipartRequest<EditMessageMediaInline>> {
        PendingRequest::new(self.bot.sdk().edit_message_media_inline(self.id.clone(), media.0))
    }
}

/// Inline edits can only refer to an existing Telegram file or remote URL.
///
/// ```compile_fail
/// use laravel_telegraph::{Telegraph, InputFile, InputMedia, InputMediaPhoto};
/// let bot = Telegraph::new("123:FIXTURE");
/// let upload = InputMedia::Photo(InputMediaPhoto::new(InputFile::memory(vec![1, 2, 3])));
/// let _ = bot.inline_message("inline").edit_media(upload);
/// ```
pub struct RemoteMedia(InputMedia);

impl RemoteMedia {
    pub fn photo(file: FileId) -> Self {
        Self(InputMedia::Photo(InputMediaPhoto::new(InputFile::file_id(file))))
    }
    pub fn video(file: FileId) -> Self {
        Self(InputMedia::Video(InputMediaVideo::new(InputFile::file_id(file))))
    }
    pub fn animation(file: FileId) -> Self {
        Self(InputMedia::Animation(InputMediaAnimation::new(InputFile::file_id(
            file,
        ))))
    }
    pub fn audio(file: FileId) -> Self {
        Self(InputMedia::Audio(InputMediaAudio::new(InputFile::file_id(file))))
    }
    pub fn document(file: FileId) -> Self {
        Self(InputMedia::Document(InputMediaDocument::new(InputFile::file_id(file))))
    }
    pub fn photo_url(url: url::Url) -> Self {
        Self(InputMedia::Photo(InputMediaPhoto::new(InputFile::url(url))))
    }
    pub fn video_url(url: url::Url) -> Self {
        Self(InputMedia::Video(InputMediaVideo::new(InputFile::url(url))))
    }
    pub fn animation_url(url: url::Url) -> Self {
        Self(InputMedia::Animation(InputMediaAnimation::new(InputFile::url(url))))
    }
    pub fn audio_url(url: url::Url) -> Self {
        Self(InputMedia::Audio(InputMediaAudio::new(InputFile::url(url))))
    }
    pub fn document_url(url: url::Url) -> Self {
        Self(InputMedia::Document(InputMediaDocument::new(InputFile::url(url))))
    }
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        let caption = caption.into();
        self.0 = match self.0 {
            InputMedia::Photo(item) => InputMedia::Photo(item.caption(caption)),
            InputMedia::Video(item) => InputMedia::Video(item.caption(caption)),
            InputMedia::Animation(item) => InputMedia::Animation(item.caption(caption)),
            InputMedia::Audio(item) => InputMedia::Audio(item.caption(caption)),
            InputMedia::Document(item) => InputMedia::Document(item.caption(caption)),
        };
        self
    }

    /// Select caption formatting instead of explicit entities.
    pub fn parse_mode(mut self, mode: ParseMode) -> Self {
        match &mut self.0 {
            InputMedia::Photo(item) => {
                item.parse_mode = Some(mode);
                item.caption_entities = None;
            }
            InputMedia::Video(item) => {
                item.parse_mode = Some(mode);
                item.caption_entities = None;
            }
            InputMedia::Animation(item) => {
                item.parse_mode = Some(mode);
                item.caption_entities = None;
            }
            InputMedia::Audio(item) => {
                item.parse_mode = Some(mode);
                item.caption_entities = None;
            }
            InputMedia::Document(item) => {
                item.parse_mode = Some(mode);
                item.caption_entities = None;
            }
        }
        self
    }

    /// Explicit caption entities replace the parse mode; offsets are UTF-16 code units.
    pub fn entities(mut self, entities: impl IntoIterator<Item = MessageEntity>) -> Self {
        let entities = Some(entities.into_iter().collect());
        match &mut self.0 {
            InputMedia::Photo(item) => {
                item.parse_mode = None;
                item.caption_entities = entities;
            }
            InputMedia::Video(item) => {
                item.parse_mode = None;
                item.caption_entities = entities;
            }
            InputMedia::Animation(item) => {
                item.parse_mode = None;
                item.caption_entities = entities;
            }
            InputMedia::Audio(item) => {
                item.parse_mode = None;
                item.caption_entities = entities;
            }
            InputMedia::Document(item) => {
                item.parse_mode = None;
                item.caption_entities = entities;
            }
        }
        self
    }
}
