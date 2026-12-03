//! A fluent Telegram Bot API adapter backed by teloxide-core.
mod attachment_limits;
mod attachments;
mod client;
mod edit;
mod error;
mod inbound;
mod message;
mod models;
mod notification;
mod operations;
mod provider;
mod request;
mod webhook;

pub use attachment_limits::AttachmentLimits;
pub use client::{Chat, MenuRequest, ScopedChat, Telegraph};
pub use edit::{InlineMessage, RemoteMedia};
pub use error::{Error, Result};
pub use inbound::{WebhookContext, receive_webhook};
pub use message::{CheckedMessageRequest, MessageRequest};
pub use models::{TelegraphBot, TelegraphChat};
pub use notification::{DeliveryFailure, TelegraphChannel, TelegraphMessage, TelegraphRoute};
pub use provider::{TelegraphConfig, TelegraphServiceProvider};
pub use request::{InvalidRequest, OperationError, OperationResult, PendingRequest};
pub use webhook::{Command, parse_command, verify_webhook_secret};

pub use teloxide_core::types::{
    BusinessConnectionId, ChatAction, ChatId, DiceEmoji, FileId, InlineKeyboardMarkup, InputFile, InputMedia,
    InputMediaAnimation, InputMediaAudio, InputMediaDocument, InputMediaPhoto, InputMediaVideo, LinkPreviewOptions,
    LivePeriod, Message, MessageEntity, MessageId, ParseMode, ReplyParameters, Seconds, ThreadId, True, Update,
};

pub mod prelude {
    pub use crate::{Chat, ChatAction, ChatId, Error, InputFile, MessageId, Result, Telegraph};
}
