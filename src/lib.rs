//! A fluent Telegram Bot API adapter backed by teloxide-core.
mod client;
mod error;
mod inbound;
mod message;
mod models;
mod notification;
mod provider;
mod webhook;

pub use client::{Chat, MenuRequest, Telegraph};
pub use error::{Error, Result};
pub use inbound::{WebhookContext, receive_webhook};
pub use message::MessageRequest;
pub use models::{TelegraphBot, TelegraphChat};
pub use notification::{DeliveryFailure, TelegraphChannel, TelegraphMessage, TelegraphRoute};
pub use provider::{TelegraphConfig, TelegraphServiceProvider};
pub use webhook::{Command, parse_command, verify_webhook_secret};

pub use teloxide_core::types::{ChatAction, ChatId, FileId, InputFile, Message, MessageId, ParseMode, Update};

pub mod prelude {
    pub use crate::{Chat, ChatAction, ChatId, Error, InputFile, MessageId, Result, Telegraph};
}
