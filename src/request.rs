use teloxide_core::{
    RequestError,
    payloads::*,
    requests::{JsonRequest, MultipartRequest, Output, Request},
    types::*,
};

use crate::Error;

type RequestCheck<R> = fn(&R) -> std::result::Result<(), InvalidRequest>;

/// A typed SDK request with the adapter's safe error conversion.
#[must_use]
pub struct PendingRequest<R>(R, Option<RequestCheck<R>>);

impl<R> PendingRequest<R> {
    pub(crate) fn new(request: R) -> Self {
        Self(request, None)
    }

    pub(crate) fn validate_with(mut self, check: RequestCheck<R>) -> Self {
        self.1 = Some(check);
        self
    }
}

impl<R: Request<Err = RequestError>> PendingRequest<R> {
    pub async fn send(self) -> OperationResult<Output<R>> {
        if let Some(validate) = self.1 {
            validate(&self.0)?;
        }
        Ok(self.0.send().await.map_err(Error::from)?)
    }
}

/// Invalid request construction; no Telegram request has been made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct InvalidRequest(pub(crate) &'static str);

impl InvalidRequest {
    pub const fn new(reason: &'static str) -> Self {
        Self(reason)
    }
}

pub type OperationResult<T> = std::result::Result<T, OperationError>;

/// Local validation failures and sanitized Telegram delivery failures.
#[derive(Debug, thiserror::Error)]
pub enum OperationError {
    #[error(transparent)]
    Invalid(#[from] InvalidRequest),
    #[error(transparent)]
    Telegram(#[from] Error),
}

pub(crate) fn validate_business_reply(
    business: bool,
    reply: Option<&ReplyParameters>,
) -> std::result::Result<(), InvalidRequest> {
    if let Some(reply) = reply {
        if reply.quote_parse_mode.is_some() && reply.quote_entities.is_some() {
            return Err(InvalidRequest(
                "Reply quote cannot contain both parse mode and entities",
            ));
        }
        if business && (reply.chat_id.is_some() || reply.allow_sending_without_reply == Some(false)) {
            return Err(InvalidRequest(
                "Business replies cannot target another chat or disallow sending without reply",
            ));
        }
        if reply.chat_id.is_some() && reply.allow_sending_without_reply == Some(true) {
            return Err(InvalidRequest("Cross-chat replies cannot allow sending without reply"));
        }
    }
    Ok(())
}

macro_rules! options {
    ($request:ty; $($method:ident($arg:ident: $ty:ty) => $setter:ident),* $(,)?) => {
        impl PendingRequest<$request> {
            $(pub fn $method(mut self, $arg: $ty) -> Self {
                self.0 = self.0.$setter($arg);
                self
            })*
        }
    };
}

macro_rules! send_options {
    ($($request:ty),+ $(,)?) => {$(
        options!($request;
            disable_notification(value: bool) => disable_notification,
            protect_content(value: bool) => protect_content,
            reply_parameters(value: ReplyParameters) => reply_parameters,
        );
        impl PendingRequest<$request> {
            pub(crate) fn validate_reply(self) -> Self {
                self.validate_with(|request| {
                    use teloxide_core::requests::HasPayload;
                    let payload = request.payload_ref();
                    validate_business_reply(payload.business_connection_id.is_some(), payload.reply_parameters.as_ref())
                })
            }
            pub fn silent(self) -> Self { self.disable_notification(true) }
            pub fn protected(self) -> Self { self.protect_content(true) }
            pub fn reply_to(self, id: MessageId) -> Self { self.reply_parameters(ReplyParameters::new(id)) }
        }
    )+};
}

send_options!(
    JsonRequest<SendMessage>,
    MultipartRequest<SendPhoto>,
    MultipartRequest<SendDocument>,
    MultipartRequest<SendSticker>,
    MultipartRequest<SendAudio>,
    MultipartRequest<SendVoice>,
    MultipartRequest<SendVideo>,
    MultipartRequest<SendVideoNote>,
    MultipartRequest<SendAnimation>,
    MultipartRequest<SendMediaGroup>,
    JsonRequest<SendLocation>,
    JsonRequest<SendContact>,
    JsonRequest<SendVenue>,
    JsonRequest<SendDice>,
);

macro_rules! caption_options {
    ($($request:ty),+ $(,)?) => {$(
        options!($request; caption(value: impl Into<String>) => caption);
        impl PendingRequest<$request> {
            /// Select a parse mode instead of explicit entities.
            pub fn parse_mode(mut self, mode: ParseMode) -> Self {
                use teloxide_core::requests::HasPayload;
                self.0.payload_mut().caption_entities = None;
                self.0 = self.0.parse_mode(mode);
                self
            }
            /// Explicit entities replace the parse mode. Offsets are UTF-16 code units.
            pub fn entities(mut self, entities: impl IntoIterator<Item = MessageEntity>) -> Self {
                use teloxide_core::requests::HasPayload;
                self.0.payload_mut().parse_mode = None;
                self.0 = self.0.caption_entities(entities);
                self
            }
            pub fn plain(mut self) -> Self {
                use teloxide_core::requests::HasPayload;
                self.0.payload_mut().parse_mode = None;
                self.0.payload_mut().caption_entities = None;
                self
            }
        }
    )+};
}
caption_options!(
    MultipartRequest<SendPhoto>,
    MultipartRequest<SendDocument>,
    MultipartRequest<SendAudio>,
    MultipartRequest<SendVoice>,
    MultipartRequest<SendVideo>,
    MultipartRequest<SendAnimation>,
    JsonRequest<EditMessageCaption>,
    JsonRequest<EditMessageCaptionInline>,
    JsonRequest<CopyMessage>,
);

macro_rules! text_format {
    ($($request:ty),+ $(,)?) => {$(
        impl PendingRequest<$request> {
            pub fn parse_mode(mut self, mode: ParseMode) -> Self {
                use teloxide_core::requests::HasPayload;
                self.0.payload_mut().entities = None;
                self.0 = self.0.parse_mode(mode);
                self
            }
            pub fn entities(mut self, entities: impl IntoIterator<Item = MessageEntity>) -> Self {
                use teloxide_core::requests::HasPayload;
                self.0.payload_mut().parse_mode = None;
                self.0 = self.0.entities(entities);
                self
            }
            pub fn plain(mut self) -> Self {
                use teloxide_core::requests::HasPayload;
                self.0.payload_mut().parse_mode = None;
                self.0.payload_mut().entities = None;
                self
            }
        }
    )+};
}
text_format!(
    JsonRequest<SendMessage>,
    JsonRequest<EditMessageText>,
    JsonRequest<EditMessageTextInline>
);

fn disabled_preview() -> LinkPreviewOptions {
    LinkPreviewOptions {
        is_disabled: true,
        url: None,
        prefer_small_media: false,
        prefer_large_media: false,
        show_above_text: false,
    }
}

options!(JsonRequest<SendMessage>; link_preview_options(value: LinkPreviewOptions) => link_preview_options);
options!(JsonRequest<EditMessageText>; link_preview_options(value: LinkPreviewOptions) => link_preview_options);
impl PendingRequest<JsonRequest<SendMessage>> {
    pub fn without_preview(self) -> Self {
        self.link_preview_options(disabled_preview())
    }
}
impl PendingRequest<JsonRequest<EditMessageText>> {
    pub fn without_preview(self) -> Self {
        self.link_preview_options(disabled_preview())
    }
}
impl PendingRequest<JsonRequest<EditMessageTextInline>> {
    pub fn without_preview(mut self) -> Self {
        self.0 = self.0.disable_web_page_preview(true);
        self
    }
}

options!(MultipartRequest<SendDocument>; thumbnail(file: InputFile) => thumbnail, without_content_type_detection(value: bool) => disable_content_type_detection);
options!(MultipartRequest<SendPhoto>; spoiler(value: bool) => has_spoiler, show_caption_above_media(value: bool) => show_caption_above_media);
options!(MultipartRequest<SendSticker>; emoji(value: impl Into<String>) => emoji);
options!(MultipartRequest<SendAudio>; duration(value: u32) => duration, performer(value: impl Into<String>) => performer, title(value: impl Into<String>) => title, thumbnail(file: InputFile) => thumbnail);
options!(MultipartRequest<SendVoice>; duration(value: u32) => duration);
options!(MultipartRequest<SendVideo>; duration(value: u32) => duration, width(value: u32) => width, height(value: u32) => height, thumbnail(file: InputFile) => thumbnail, cover(file: InputFile) => cover, start_timestamp(value: Seconds) => start_timestamp, supports_streaming(value: bool) => supports_streaming, spoiler(value: bool) => has_spoiler, show_caption_above_media(value: bool) => show_caption_above_media);
options!(MultipartRequest<SendVideoNote>; duration(value: u32) => duration, length(value: u32) => length, thumbnail(file: InputFile) => thumbnail);
options!(MultipartRequest<SendAnimation>; duration(value: u32) => duration, width(value: u32) => width, height(value: u32) => height, thumbnail(file: InputFile) => thumbnail, spoiler(value: bool) => has_spoiler, show_caption_above_media(value: bool) => show_caption_above_media);
options!(JsonRequest<SendLocation>; horizontal_accuracy(value: f64) => horizontal_accuracy, live_period(value: LivePeriod) => live_period, heading(value: u16) => heading, proximity_alert_radius(value: u32) => proximity_alert_radius);
options!(JsonRequest<SendContact>; last_name(value: impl Into<String>) => last_name, vcard(value: impl Into<String>) => vcard);
options!(JsonRequest<SendVenue>; foursquare_id(value: impl Into<String>) => foursquare_id, foursquare_type(value: impl Into<String>) => foursquare_type, google_place_id(value: impl Into<String>) => google_place_id, google_place_type(value: impl Into<String>) => google_place_type);
options!(JsonRequest<SendDice>; emoji(value: DiceEmoji) => emoji);
options!(JsonRequest<PinChatMessage>; disable_notification(value: bool) => disable_notification);
options!(JsonRequest<ForwardMessage>; disable_notification(value: bool) => disable_notification, protect_content(value: bool) => protect_content, video_start_timestamp(value: Seconds) => video_start_timestamp);
options!(JsonRequest<ForwardMessages>; disable_notification(value: bool) => disable_notification, protect_content(value: bool) => protect_content);
options!(JsonRequest<CopyMessage>; disable_notification(value: bool) => disable_notification, protect_content(value: bool) => protect_content, video_start_timestamp(value: Seconds) => video_start_timestamp, show_caption_above_media(value: bool) => show_caption_above_media, reply_parameters(value: ReplyParameters) => reply_parameters);
options!(JsonRequest<CopyMessages>; disable_notification(value: bool) => disable_notification, protect_content(value: bool) => protect_content, remove_caption(value: bool) => remove_caption);
options!(JsonRequest<EditMessageText>; reply_markup(value: InlineKeyboardMarkup) => reply_markup);
options!(JsonRequest<EditMessageTextInline>; reply_markup(value: InlineKeyboardMarkup) => reply_markup);
options!(JsonRequest<EditMessageCaption>; reply_markup(value: InlineKeyboardMarkup) => reply_markup, show_caption_above_media(value: bool) => show_caption_above_media);
options!(JsonRequest<EditMessageCaptionInline>; reply_markup(value: InlineKeyboardMarkup) => reply_markup);
options!(MultipartRequest<EditMessageMedia>; reply_markup(value: InlineKeyboardMarkup) => reply_markup);
options!(MultipartRequest<EditMessageMediaInline>; reply_markup(value: InlineKeyboardMarkup) => reply_markup);

impl PendingRequest<JsonRequest<CopyMessage>> {
    pub(crate) fn validate_copy_reply(self) -> Self {
        self.validate_with(|req| {
            use teloxide_core::requests::HasPayload;
            validate_business_reply(false, req.payload_ref().reply_parameters.as_ref())
        })
    }
}
