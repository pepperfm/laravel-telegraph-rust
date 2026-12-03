use crate::{CallbackData, InvalidRequest, WebhookContext, parse_command};
use std::{collections::HashMap, future::Future, pin::Pin};
use teloxide_core::types::*;

type HandlerFuture = Pin<Box<dyn Future<Output = laravel::Result<()>> + Send>>;
type Handler<T> = Box<dyn Fn(WebhookContext, T) -> HandlerFuture + Send + Sync>;
type EventHandler = Box<dyn Fn(WebhookContext) -> HandlerFuture + Send + Sync>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnhandledUpdate {
    UnknownCommand,
    UnknownAction,
    MalformedCallback,
    UnknownEvent,
    Event,
}

/// Explicit allowlist of commands, legacy actions and SDK event handlers.
/// Commands/actions take priority; unmatched updates go to native event handlers
/// then the application fallback. No implicit persistence or authorization.
#[derive(Default)]
pub struct HandlerRegistry {
    usernames: HashMap<i64, String>,
    commands: HashMap<String, Handler<String>>,
    actions: HashMap<String, Handler<CallbackData>>,
    events: HashMap<AllowedUpdate, EventHandler>,
    fallback: Option<Handler<UnhandledUpdate>>,
}

fn boxed<T, F, Fut>(handler: F) -> Handler<T>
where
    F: Fn(WebhookContext, T) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = laravel::Result<()>> + Send + 'static,
{
    Box::new(move |context, value| Box::pin(handler(context, value)))
}

impl HandlerRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// The username must belong to this stored bot ID, not to the sender.
    pub fn bot_username(&mut self, bot_id: i64, username: impl Into<String>) -> Result<&mut Self, InvalidRequest> {
        let username = username.into();
        if bot_id <= 0
            || username.is_empty()
            || username.len() > 32
            || !username.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            || self.usernames.contains_key(&bot_id)
        {
            return Err(InvalidRequest::new("Invalid or duplicate bot username registration"));
        }
        self.usernames.insert(bot_id, username);
        Ok(self)
    }

    pub fn on_command<F, Fut>(&mut self, name: &str, handler: F) -> Result<&mut Self, InvalidRequest>
    where
        F: Fn(WebhookContext, String) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<()>> + Send + 'static,
    {
        if !parse_command(&format!("/{name}"), "").is_some_and(|c| c.name == name && c.arguments.is_empty())
            || self.commands.contains_key(name)
        {
            return Err(InvalidRequest::new("Invalid or duplicate command registration"));
        }
        self.commands.insert(name.into(), boxed(handler));
        Ok(self)
    }

    pub fn on_action<F, Fut>(&mut self, name: &str, handler: F) -> Result<&mut Self, InvalidRequest>
    where
        F: Fn(WebhookContext, CallbackData) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<()>> + Send + 'static,
    {
        if CallbackData::new(name)?.action() != name || self.actions.contains_key(name) {
            return Err(InvalidRequest::new("Invalid or duplicate action registration"));
        }
        self.actions.insert(name.into(), boxed(handler));
        Ok(self)
    }

    pub fn fallback<F, Fut>(&mut self, handler: F) -> Result<&mut Self, InvalidRequest>
    where
        F: Fn(WebhookContext, UnhandledUpdate) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<()>> + Send + 'static,
    {
        if self.fallback.is_some() {
            return Err(InvalidRequest::new("Duplicate fallback registration"));
        }
        self.fallback = Some(boxed(handler));
        Ok(self)
    }

    /// Dispatch an authenticated webhook or caller-provided polling context.
    /// Without a fallback, unmatched events are acknowledged. Handler failures
    /// are propagated unchanged; malformed SDK errors are never acknowledged.
    /// Callers own retry/idempotency policy.
    pub async fn dispatch(&self, context: WebhookContext) -> laravel::Result<()> {
        if matches!(&context.update.kind, UpdateKind::Error(_)) {
            if !crate::inbound::is_unknown_sdk_error(&context.update) {
                return Err(laravel::Error::msg("Malformed Telegram update"));
            }
            if let Some(handler) = &self.fallback {
                return handler(context, UnhandledUpdate::UnknownEvent).await;
            }
            return Ok(());
        }
        let mut reason = UnhandledUpdate::Event;
        let username = self
            .usernames
            .get(&context.bot.id)
            .map(String::as_str)
            .unwrap_or_default();
        if let Some(command) = context.command(username) {
            if let Some(handler) = self.commands.get(command.name) {
                let arguments = command.arguments.to_owned();
                return handler(context, arguments).await;
            }
            reason = UnhandledUpdate::UnknownCommand;
        }
        if let UpdateKind::CallbackQuery(query) = &context.update.kind {
            match query.data.as_deref().map(CallbackData::decode) {
                Some(Ok(data)) => {
                    if let Some(handler) = self.actions.get(data.action()) {
                        return handler(context, data).await;
                    }
                    reason = UnhandledUpdate::UnknownAction;
                }
                Some(Err(_)) => reason = UnhandledUpdate::MalformedCallback,
                None => {}
            }
        }
        if let Some(handler) = event_kind(&context.update.kind).and_then(|kind| self.events.get(&kind)) {
            return handler(context).await;
        }
        if let Some(handler) = &self.fallback {
            return handler(context, reason).await;
        }
        Ok(())
    }
}

macro_rules! native_handlers {
    ($($method:ident => $variant:ident($payload:ty)),+ $(,)?) => {
        fn event_kind(kind: &UpdateKind) -> Option<AllowedUpdate> {
            match kind {
                $(UpdateKind::$variant(_) => Some(AllowedUpdate::$variant),)+
                UpdateKind::Error(_) => None,
            }
        }
        impl HandlerRegistry {
            $(pub fn $method<F, Fut>(&mut self, handler: F) -> Result<&mut Self, InvalidRequest>
            where F: Fn(WebhookContext, $payload) -> Fut + Send + Sync + 'static,
                Fut: Future<Output = laravel::Result<()>> + Send + 'static,
            {
                if self.events.contains_key(&AllowedUpdate::$variant) {
                    return Err(InvalidRequest::new("Duplicate native event registration"));
                }
                self.events.insert(AllowedUpdate::$variant, Box::new(move |context| {
                    let UpdateKind::$variant(event) = &context.update.kind else {
                        return Box::pin(async { Err(laravel::Error::msg("Native event dispatch mismatch")) });
                    };
                    let event = event.clone();
                    Box::pin(handler(context, event))
                }));
                Ok(self)
            })+
        }
    };
}

native_handlers!(
    on_message => Message(Message),
    on_edited_message => EditedMessage(Message),
    on_channel_post => ChannelPost(Message),
    on_edited_channel_post => EditedChannelPost(Message),
    on_business_connection => BusinessConnection(BusinessConnection),
    on_business_message => BusinessMessage(Message),
    on_edited_business_message => EditedBusinessMessage(Message),
    on_deleted_business_messages => DeletedBusinessMessages(BusinessMessagesDeleted),
    on_message_reaction => MessageReaction(MessageReactionUpdated),
    on_message_reaction_count => MessageReactionCount(MessageReactionCountUpdated),
    on_inline_query => InlineQuery(InlineQuery),
    on_chosen_inline_result => ChosenInlineResult(ChosenInlineResult),
    on_callback_query => CallbackQuery(CallbackQuery),
    on_shipping_query => ShippingQuery(ShippingQuery),
    on_pre_checkout_query => PreCheckoutQuery(PreCheckoutQuery),
    on_purchased_paid_media => PurchasedPaidMedia(PaidMediaPurchased),
    on_poll => Poll(Poll),
    on_poll_answer => PollAnswer(PollAnswer),
    on_my_chat_member => MyChatMember(ChatMemberUpdated),
    on_chat_member => ChatMember(ChatMemberUpdated),
    on_chat_join_request => ChatJoinRequest(ChatJoinRequest),
    on_chat_boost => ChatBoost(ChatBoostUpdated),
    on_removed_chat_boost => RemovedChatBoost(ChatBoostRemoved),
);
