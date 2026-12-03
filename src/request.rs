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
    JsonRequest<SendPoll>,
    JsonRequest<SendGame>,
    JsonRequest<SendInvoice>,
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
options!(JsonRequest<EditMessageCaption>; show_caption_above_media(value: bool) => show_caption_above_media);

// Only endpoints that accept ReplyMarkup receive these methods. The final
// check includes reply validation regardless of the order of setters.
macro_rules! markup_options {
    ($($request:ty),+ $(,)?) => {$(
        impl PendingRequest<$request> {
            pub(crate) fn validate_reply(self) -> Self {
                self.validate_with(|req| {
                    use teloxide_core::requests::HasPayload;
                    let p = req.payload_ref();
                    let business = p.business_connection_id.is_some();
                    validate_business_reply(business, p.reply_parameters.as_ref())?;
                    crate::keyboard::validate_markup(p.reply_markup.as_ref(), business)
                })
            }

            pub fn reply_markup(mut self, markup: impl Into<ReplyMarkup>) -> Self {
                self.0 = self.0.reply_markup(markup.into());
                self
            }
        }
    )+};
}

markup_options!(
    JsonRequest<SendMessage>,
    MultipartRequest<SendPhoto>,
    MultipartRequest<SendDocument>,
    MultipartRequest<SendSticker>,
    MultipartRequest<SendAudio>,
    MultipartRequest<SendVoice>,
    MultipartRequest<SendVideo>,
    MultipartRequest<SendVideoNote>,
    MultipartRequest<SendAnimation>,
    JsonRequest<SendLocation>,
    JsonRequest<SendContact>,
    JsonRequest<SendVenue>,
    JsonRequest<SendDice>,
);

impl PendingRequest<MultipartRequest<SendMediaGroup>> {
    pub(crate) fn validate_reply(self) -> Self {
        self.validate_with(|req| {
            use teloxide_core::requests::HasPayload;
            let p = req.payload_ref();
            validate_business_reply(p.business_connection_id.is_some(), p.reply_parameters.as_ref())
        })
    }
}

macro_rules! inline_markup_options {
    ($($request:ty),+ $(,)?) => {$(
        impl PendingRequest<$request> {
            pub(crate) fn validate_edit_markup(self) -> Self {
                self.validate_with(|req| {
                    use teloxide_core::requests::HasPayload;
                    let p = req.payload_ref();
                    if let Some(markup) = &p.reply_markup {
                        crate::keyboard::validate_inline_markup(markup, p.business_connection_id.is_some())?;
                    }
                    Ok(())
                })
            }

            pub fn reply_markup(mut self, markup: InlineKeyboardMarkup) -> Self {
                self.0 = self.0.reply_markup(markup);
                self
            }
        }
    )+};
}
inline_markup_options!(
    JsonRequest<EditMessageText>,
    JsonRequest<EditMessageTextInline>,
    JsonRequest<EditMessageCaption>,
    JsonRequest<EditMessageCaptionInline>,
    MultipartRequest<EditMessageMedia>,
    MultipartRequest<EditMessageMediaInline>,
    JsonRequest<EditMessageReplyMarkup>,
    JsonRequest<EditMessageReplyMarkupInline>,
);

options!(JsonRequest<AnswerCallbackQuery>; text(value: impl Into<String>) => text, show_alert(value: bool) => show_alert, url(value: url::Url) => url, cache_time(value: u32) => cache_time);

impl PendingRequest<JsonRequest<CopyMessage>> {
    pub fn reply_markup(mut self, markup: impl Into<ReplyMarkup>) -> Self {
        self.0 = self.0.reply_markup(markup.into());
        self
    }

    pub(crate) fn validate_copy_reply(self) -> Self {
        self.validate_with(|req| {
            use teloxide_core::requests::HasPayload;
            let p = req.payload_ref();
            validate_business_reply(false, p.reply_parameters.as_ref())?;
            crate::keyboard::validate_markup(p.reply_markup.as_ref(), false)
        })
    }
}

impl PendingRequest<MultipartRequest<SetWebhook>> {
    pub fn certificate(mut self, file: InputFile) -> Self {
        self.0 = self.0.certificate(file);
        self
    }
    pub fn ip_address(mut self, ip: std::net::IpAddr) -> Self {
        self.0 = self.0.ip_address(ip.to_string());
        self
    }
    pub fn max_connections(mut self, count: u8) -> Self {
        self.0 = self.0.max_connections(count);
        self
    }
    pub fn allowed_updates(mut self, updates: impl IntoIterator<Item = AllowedUpdate>) -> Self {
        self.0 = self.0.allowed_updates(updates);
        self
    }
    pub fn drop_pending_updates(mut self, drop: bool) -> Self {
        self.0 = self.0.drop_pending_updates(drop);
        self
    }
}

impl PendingRequest<JsonRequest<DeleteWebhook>> {
    pub fn drop_pending_updates(mut self, drop: bool) -> Self {
        self.0 = self.0.drop_pending_updates(drop);
        self
    }
}

impl PendingRequest<JsonRequest<AnswerPreCheckoutQuery>> {
    pub fn error_message(mut self, message: impl Into<String>) -> Self {
        self.0 = self.0.error_message(message);
        self
    }
}

options!(JsonRequest<SetMyCommands>; scope(value: BotCommandScope) => scope, language_code(value: impl Into<String>) => language_code);

options!(JsonRequest<GetMyCommands>; scope(value: BotCommandScope) => scope, language_code(value: impl Into<String>) => language_code);

options!(JsonRequest<DeleteMyCommands>; scope(value: BotCommandScope) => scope, language_code(value: impl Into<String>) => language_code);

options!(JsonRequest<GetUserProfilePhotos>; offset(value: u32) => offset, limit(value: u8) => limit);

options!(JsonRequest<SetMessageReaction>; is_big(value: bool) => is_big);

options!(JsonRequest<CreateForumTopic>; icon_color(value: Rgb) => icon_color, icon_custom_emoji_id(value: CustomEmojiId) => icon_custom_emoji_id);

options!(JsonRequest<EditForumTopic>; name(value: impl Into<String>) => name, icon_custom_emoji_id(value: CustomEmojiId) => icon_custom_emoji_id);

// Keep the SDK's native timestamp type without introducing a direct chrono
// dependency. Epoch zero is meaningful only for an explicitly edited expiry.
macro_rules! timestamp_option {
    ($payload:ty, $method:ident, $setter:ident, $allow_zero:literal) => {
        impl PendingRequest<JsonRequest<$payload>> {
            pub fn $method(mut self, unix_seconds: u32) -> std::result::Result<Self, InvalidRequest> {
                if unix_seconds == 0 && !$allow_zero {
                    return Err(InvalidRequest::new(
                        "Omit the timestamp for an unbounded interval",
                    ));
                }
                // UntilDate treats zero as Forever. Obtain the native epoch
                // from the representable timestamp one without a new dependency.
                let UntilDate::Date(date) =
                    serde_json::from_value::<UntilDate>(serde_json::Value::from(unix_seconds.max(1)))
                        .map_err(|_| InvalidRequest::new("Invalid Unix timestamp"))?
                else {
                    return Err(InvalidRequest::new("Invalid Unix timestamp"));
                };
                let date = date - std::time::Duration::from_secs(u64::from(unix_seconds == 0));
                self.0 = self.0.$setter(date);
                Ok(self)
            }
        }
    };
}

options!(JsonRequest<CreateChatInviteLink>; name(value: impl Into<String>) => name, member_limit(value: u32) => member_limit, creates_join_request(value: bool) => creates_join_request);
timestamp_option!(CreateChatInviteLink, expire_at, expire_date, false);

options!(JsonRequest<EditChatInviteLink>; name(value: impl Into<String>) => name, member_limit(value: u32) => member_limit, creates_join_request(value: bool) => creates_join_request);
timestamp_option!(EditChatInviteLink, expire_at, expire_date, true);

options!(JsonRequest<BanChatMember>; revoke_messages(value: bool) => revoke_messages);
options!(JsonRequest<UnbanChatMember>; only_if_banned(value: bool) => only_if_banned);
options!(JsonRequest<RestrictChatMember>; use_independent_chat_permissions(value: bool) => use_independent_chat_permissions);
options!(JsonRequest<SetChatPermissions>; use_independent_chat_permissions(value: bool) => use_independent_chat_permissions);
timestamp_option!(BanChatMember, until, until_date, false);
timestamp_option!(RestrictChatMember, until, until_date, false);

options!(JsonRequest<PromoteChatMember>; is_anonymous(value: bool) => is_anonymous, can_manage_chat(value: bool) => can_manage_chat, can_post_messages(value: bool) => can_post_messages, can_edit_messages(value: bool) => can_edit_messages, can_delete_messages(value: bool) => can_delete_messages, can_post_stories(value: bool) => can_post_stories, can_edit_stories(value: bool) => can_edit_stories, can_delete_stories(value: bool) => can_delete_stories, can_manage_video_chats(value: bool) => can_manage_video_chats, can_restrict_members(value: bool) => can_restrict_members, can_promote_members(value: bool) => can_promote_members, can_change_info(value: bool) => can_change_info, can_invite_users(value: bool) => can_invite_users, can_pin_messages(value: bool) => can_pin_messages, can_manage_topics(value: bool) => can_manage_topics);

timestamp_option!(SendPoll, close_at, close_date, false);
options!(JsonRequest<SendPoll>;
    anonymous(value: bool) => is_anonymous,
    multiple_answers(value: bool) => allows_multiple_answers,
    explanation(value: impl Into<String>) => explanation,
    open_period(value: u16) => open_period,
    closed(value: bool) => is_closed,
);
impl PendingRequest<JsonRequest<SendPoll>> {
    pub fn quiz(mut self, correct_index: u8) -> Self {
        self.0 = self.0.type_(PollType::Quiz).correct_option_id(correct_index);
        self
    }

    pub fn reply_markup(mut self, markup: impl Into<ReplyMarkup>) -> Self {
        self.0 = self.0.reply_markup(markup.into());
        self
    }

    pub(crate) fn validate_poll(self) -> Self {
        self.validate_with(|req| {
            use teloxide_core::requests::HasPayload;
            crate::poll::validate_poll(req.payload_ref())
        })
    }
}
impl PendingRequest<JsonRequest<StopPoll>> {
    pub fn reply_markup(mut self, markup: InlineKeyboardMarkup) -> Self {
        self.0 = self.0.reply_markup(markup);
        self
    }
    pub(crate) fn validate_poll_stop(self) -> Self {
        self.validate_with(|req| {
            use teloxide_core::requests::HasPayload;
            crate::poll::validate_poll_stop(req.payload_ref())
        })
    }
}

options!(JsonRequest<AnswerInlineQuery>; cache_time(value: u32) => cache_time, personal(value: bool) => is_personal, next_offset(value: impl Into<String>) => next_offset, button(value: InlineQueryResultsButton) => button);
impl PendingRequest<JsonRequest<AnswerInlineQuery>> {
    pub(crate) fn validate_inline_answer(self) -> Self {
        self.validate_with(|req| {
            use teloxide_core::requests::HasPayload;
            crate::inline::validate_answer(req.payload_ref())
        })
    }
}

macro_rules! invoice_options {
    ($payload:ty) => {
        options!(JsonRequest<$payload>;
            provider_token(value: impl Into<String>) => provider_token,
            max_tip_amount(value: u32) => max_tip_amount,
            provider_data(value: impl Into<String>) => provider_data,
            need_name(value: bool) => need_name,
            need_phone_number(value: bool) => need_phone_number,
            need_email(value: bool) => need_email,
            need_shipping_address(value: bool) => need_shipping_address,
            send_phone_number_to_provider(value: bool) => send_phone_number_to_provider,
            send_email_to_provider(value: bool) => send_email_to_provider,
            flexible(value: bool) => is_flexible,
        );
        impl PendingRequest<JsonRequest<$payload>> {
            pub fn suggested_tips(mut self, amounts: impl IntoIterator<Item = u32>) -> Self {
                self.0 = self.0.suggested_tip_amounts(amounts);
                self
            }
        }
    };
}

invoice_options!(SendInvoice);
invoice_options!(CreateInvoiceLink);
options!(JsonRequest<SendInvoice>; reply_markup(value: InlineKeyboardMarkup) => reply_markup, start_parameter(value: impl Into<String>) => start_parameter, photo_url(value: url::Url) => photo_url, photo_size(value: u32) => photo_size, photo_width(value: u32) => photo_width, photo_height(value: u32) => photo_height);
options!(JsonRequest<CreateInvoiceLink>; business_connection(value: BusinessConnectionId) => business_connection_id, subscription_period(value: Seconds) => subscription_period);
options!(JsonRequest<SendGame>; reply_markup(value: InlineKeyboardMarkup) => reply_markup);
options!(JsonRequest<SetGameScore>; force(value: bool) => force, disable_edit_message(value: bool) => disable_edit_message);
options!(JsonRequest<SetGameScoreInline>; force(value: bool) => force, disable_edit_message(value: bool) => disable_edit_message);
options!(JsonRequest<AnswerShippingQuery>; error_message(value: impl Into<String>) => error_message);
impl PendingRequest<JsonRequest<AnswerShippingQuery>> {
    pub fn shipping_options(mut self, values: impl IntoIterator<Item = ShippingOption>) -> Self {
        self.0 = self.0.shipping_options(values);
        self
    }
}
macro_rules! payment_validate {
    ($payload:ty, $method:ident) => {
        impl PendingRequest<JsonRequest<$payload>> {
            pub(crate) fn $method(self) -> Self {
                self.validate_with(|req| {
                    use teloxide_core::requests::HasPayload;
                    crate::payment::$method(req.payload_ref())
                })
            }
        }
    };
}
payment_validate!(SendInvoice, validate_invoice);
payment_validate!(CreateInvoiceLink, validate_invoice_link);
payment_validate!(SendGame, validate_game);
payment_validate!(AnswerShippingQuery, validate_shipping);
