//! A fluent Telegram Bot API adapter backed by teloxide-core.
mod attachment_limits;
mod attachments;
mod bot;
mod callback;
mod chat_management;
mod client;
mod edit;
mod error;
mod files;
mod handler;
mod inbound;
mod inline;
mod keyboard;
mod members;
mod message;
mod models;
mod notification;
mod operations;
mod payment;
mod poll;
mod polling;
mod provider;
mod request;
mod storage;
mod webhook;

pub use attachment_limits::AttachmentLimits;
pub use callback::CallbackData;
pub use client::{Chat, MenuRequest, ScopedChat, Telegraph};
pub use edit::{InlineMessage, RemoteMedia};
pub use error::{Error, Result};
pub use files::{DownloadLimits, FileError};
pub use handler::{HandlerRegistry, UnhandledUpdate};
pub use inbound::{WebhookContext, decode_update, receive_webhook};
pub use keyboard::{Button, Keyboard, ReplyButton, ReplyKeyboard};
pub use message::{CheckedMessageRequest, MessageRequest};
pub use models::{TelegraphBot, TelegraphChat};
pub use notification::{DeliveryFailure, TelegraphChannel, TelegraphMessage, TelegraphRoute};
pub use polling::PollRequest;
pub use provider::{TelegraphConfig, TelegraphServiceProvider};
pub use request::{InvalidRequest, OperationError, OperationResult, PendingRequest};
pub use storage::StateScope;
pub use teloxide_core::types as telegram_types;
pub use webhook::{Command, parse_command, verify_webhook_secret};

pub use teloxide_core::types::{
    AllowedUpdate, BusinessConnection, BusinessConnectionId, ButtonRequest, CallbackQueryId, ChatAction, ChatId,
    CopyTextButton, DiceEmoji, FileId, ForceReply, InlineKeyboardButton, InlineKeyboardButtonKind,
    InlineKeyboardMarkup, InlineQueryId, InlineQueryResult, InlineQueryResultsButton, InputFile, InputMedia,
    InputMediaAnimation, InputMediaAudio, InputMediaDocument, InputMediaPhoto, InputMediaVideo, InputPollOption,
    KeyboardButton, KeyboardButtonPollType, KeyboardMarkup, KeyboardRemove, LabeledPrice, LinkPreviewOptions,
    LivePeriod, LoginUrl, Message, MessageEntity, MessageId, ParseMode, Poll, PollType, PreCheckoutQueryId,
    RefundedPayment, ReplyMarkup, ReplyParameters, Seconds, ShippingOption, ShippingQueryId, SuccessfulPayment,
    TelegramTransactionId, ThreadId, True, Update, UpdateId, UserId, WebAppInfo, WebhookInfo,
};

pub mod prelude {
    pub use crate::{Chat, ChatAction, ChatId, Error, InputFile, MessageId, Result, Telegraph};
}
