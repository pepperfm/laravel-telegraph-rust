use teloxide_core::{
    Bot,
    payloads::{SetChatMenuButtonSetters, SetWebhookSetters},
    requests::Requester,
    types::{
        BusinessConnectionId, ChatAction, ChatId, InputFile, MenuButton, Message, MessageId, ParseMode, ThreadId,
        WebAppInfo,
    },
};
use url::Url;

use crate::{AttachmentLimits, CheckedMessageRequest, Error, MessageRequest, Result};

#[derive(Clone)]
pub struct Telegraph {
    pub(crate) bot: Bot,
    pub(crate) parse_mode: Option<ParseMode>,
    attachment_limits: AttachmentLimits,
    pub(crate) polling_http_timeout: Option<std::time::Duration>,
}

impl Telegraph {
    /// Create a client with the SDK's default timeouts and credential-safe redirect policy.
    ///
    /// # Panics
    /// Like the original SDK constructor, panics if HTTP client initialization fails.
    /// Use try_new for recoverable initialization errors.
    #[expect(
        clippy::expect_used,
        reason = "Preserve the existing infallible SDK constructor contract without an insecure fallback"
    )]
    pub fn new(token: impl Into<String>) -> Self {
        Self::try_new(token).expect("Could not initialize Telegraph HTTP client")
    }

    pub fn try_new(token: impl Into<String>) -> std::result::Result<Self, crate::InvalidRequest> {
        Self::try_with_builder(token, teloxide_core::net::default_reqwest_settings())
    }

    pub(crate) fn try_with_builder(
        token: impl Into<String>,
        builder: reqwest::ClientBuilder,
    ) -> std::result::Result<Self, crate::InvalidRequest> {
        let client = builder
            .timeout(std::time::Duration::from_secs(17))
            .referer(false)
            .retry(reqwest::retry::never())
            .redirect(reqwest::redirect::Policy::custom(|attempt| {
                attempt.error("Telegram redirects are disabled")
            }))
            .build()
            .map_err(|_| crate::InvalidRequest::new("Could not initialize Telegraph HTTP client"))?;
        Ok(Self::from_bot(Bot::with_client(token, client))
            .with_polling_http_timeout(std::time::Duration::from_secs(17)))
    }

    /// Use a caller-configured SDK client. The caller must disable automatic redirects
    /// and Referer headers: Telegram request URLs contain credentials.
    /// Disable automatic retries to avoid replaying non-idempotent operations.
    pub fn from_bot(bot: Bot) -> Self {
        Self {
            bot,
            parse_mode: Some(ParseMode::Html),
            attachment_limits: AttachmentLimits::default(),
            polling_http_timeout: None,
        }
    }

    pub fn default_parse_mode(mut self, mode: Option<ParseMode>) -> Self {
        self.parse_mode = mode;
        self
    }

    pub fn with_attachment_limits(mut self, limits: AttachmentLimits) -> Self {
        self.attachment_limits = limits;
        self
    }

    pub fn attachment_limits(&self) -> &AttachmentLimits {
        &self.attachment_limits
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

    /// Address a forum thread without changing the original chat.
    pub fn in_thread(&self, id: ThreadId) -> ScopedChat {
        ScopedChat::new(self.clone()).in_thread(id)
    }

    /// Send on behalf of a business connection without changing the original chat.
    pub fn in_business(&self, id: BusinessConnectionId) -> ScopedChat {
        ScopedChat::new(self.clone()).in_business(id)
    }

    pub fn message(&self, text: impl Into<String>) -> MessageRequest {
        MessageRequest::new(self.clone(), text.into(), self.client.parse_mode)
    }

    pub fn html(&self, text: impl Into<String>) -> MessageRequest {
        self.message(text).parse_mode(Some(ParseMode::Html))
    }

    pub fn markdown_v2(&self, text: impl Into<String>) -> MessageRequest {
        self.message(text).parse_mode(Some(ParseMode::MarkdownV2))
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

/// A chat with explicit message scope. Only operations supporting that scope are exposed.
///
/// Telegram still validates whether the destination permits the selected thread or business connection.
///
/// ```compile_fail
/// use laravel_telegraph::{Telegraph, ChatId, MessageId, ThreadId};
/// let chat = Telegraph::new("123:FIXTURE").chat(ChatId(123));
/// let scoped = chat.in_thread(ThreadId(MessageId(7)));
/// // Deletion has no thread parameter and must use the unscoped chat.
/// let _ = scoped.delete_message(MessageId(1));
/// ```
#[derive(Clone)]
pub struct ScopedChat {
    pub(crate) chat: Chat,
    pub(crate) thread: Option<ThreadId>,
    pub(crate) business: Option<BusinessConnectionId>,
}

impl ScopedChat {
    pub(crate) fn new(chat: Chat) -> Self {
        Self {
            chat,
            thread: None,
            business: None,
        }
    }

    pub fn id(&self) -> ChatId {
        self.chat.id()
    }

    pub fn in_thread(mut self, id: ThreadId) -> Self {
        self.thread = Some(id);
        self
    }

    pub fn in_business(mut self, id: BusinessConnectionId) -> Self {
        self.business = Some(id);
        self
    }

    pub fn message(&self, text: impl Into<String>) -> CheckedMessageRequest {
        CheckedMessageRequest::new(self.chat.message(text).with_scope(self.thread, self.business.clone()))
    }

    pub fn html(&self, text: impl Into<String>) -> CheckedMessageRequest {
        self.message(text).parse_mode(Some(ParseMode::Html))
    }

    pub fn markdown_v2(&self, text: impl Into<String>) -> CheckedMessageRequest {
        self.message(text).parse_mode(Some(ParseMode::MarkdownV2))
    }

    #[allow(deprecated)]
    pub fn markdown(&self, text: impl Into<String>) -> CheckedMessageRequest {
        self.message(text).parse_mode(Some(ParseMode::Markdown))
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
