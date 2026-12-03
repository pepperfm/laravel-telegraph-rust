use std::{collections::HashMap, future::Future, pin::Pin, sync::Arc};

use crate::{AttachmentLimits, ParseMode, WebhookContext, webhook};
use laravel::{
    config::{Config, Env},
    container::{Container, Registrar},
    foundation::ServiceProvider,
};

#[derive(Clone)]
pub struct TelegraphConfig {
    pub default_parse_mode: Option<ParseMode>,
    /// Configurable opt-in local attachment checks.
    pub attachment_limits: AttachmentLimits,
    /// Optional trusted Bot API server; defaults to Telegram. Never set from a request.
    pub api_url: Option<url::Url>,
    /// Enable only for a fresh database. Existing DefStudio tables are reused as-is.
    pub install_migrations: bool,
    secrets: HashMap<i64, String>,
}

impl Default for TelegraphConfig {
    fn default() -> Self {
        Self {
            default_parse_mode: Some(ParseMode::Html),
            attachment_limits: AttachmentLimits::default(),
            api_url: None,
            install_migrations: false,
            secrets: HashMap::new(),
        }
    }
}

impl TelegraphConfig {
    pub fn set_webhook_secret(&mut self, bot_id: i64, secret: impl Into<String>) {
        self.secrets.insert(bot_id, secret.into());
    }

    pub(crate) fn secret(&self, bot_id: i64) -> Option<&str> {
        self.secrets.get(&bot_id).map(String::as_str)
    }

    fn validate(&self) -> laravel::Result<()> {
        for (id, secret) in &self.secrets {
            if *id <= 0 || !webhook::valid_secret(secret) {
                return Err(laravel::Error::msg("Invalid Telegraph webhook configuration"));
            }
        }
        let unique: std::collections::HashSet<_> = self.secrets.values().collect();
        if unique.len() != self.secrets.len() {
            return Err(laravel::Error::msg(
                "Telegraph webhook secrets must be distinct per bot",
            ));
        }
        Ok(())
    }
}

type HandlerFuture = Pin<Box<dyn Future<Output = laravel::Result<()>> + Send>>;
type Handler = dyn Fn(WebhookContext) -> HandlerFuture + Send + Sync;

#[derive(Clone)]
pub(crate) struct WebhookHandler(pub(crate) Arc<Handler>);

#[derive(Default)]
pub struct TelegraphServiceProvider {
    handler: Option<WebhookHandler>,
}

impl TelegraphServiceProvider {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_registry(self, registry: crate::HandlerRegistry) -> Self {
        let registry = Arc::new(registry);
        self.with_webhook(move |context| {
            let registry = Arc::clone(&registry);
            async move { registry.dispatch(context).await }
        })
    }

    /// The application owns command authorization, unknown-chat policy and domain behavior.
    pub fn with_webhook<F, Fut>(mut self, handler: F) -> Self
    where
        F: Fn(WebhookContext) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<()>> + Send + 'static,
    {
        self.handler = Some(WebhookHandler(Arc::new(move |context| Box::pin(handler(context)))));
        self
    }
}

impl ServiceProvider for TelegraphServiceProvider {
    fn config(&self, config: &mut Config, _: &Env) {
        config.set(TelegraphConfig::default());
    }

    fn register(&self, app: &mut Registrar) {
        if app.config().section::<TelegraphConfig>().install_migrations {
            app.migrations().add(laravel::db::migrations!("database/migrations"));
        }
        if let Some(handler) = self.handler.clone() {
            app.singleton(move |_| {
                let handler = handler.clone();
                async move { Ok(handler) }
            });
            app.routing().api(|route| {
                route.post("/telegraph/{bot_id}/webhook", crate::inbound::receive_bounded_webhook);
            });
        }
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        app.config().section::<TelegraphConfig>().validate()
    }
}
