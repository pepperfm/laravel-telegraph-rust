use std::{collections::HashMap, future::Future, pin::Pin, sync::Arc};

use crate::{AttachmentLimits, ParseMode, WebhookContext, webhook};
use laravel::{
    config::{Config, Env},
    container::{Container, Registrar},
    foundation::ServiceProvider,
};

laravel::db::migrations!(fn telegraph_migrations = "database/migrations");

type ClientBuilder = dyn Fn(reqwest::ClientBuilder) -> reqwest::ClientBuilder + Send + Sync;

#[derive(Clone)]
pub struct TelegraphConfig {
    pub default_parse_mode: Option<ParseMode>,
    /// Configurable opt-in local attachment checks.
    pub attachment_limits: AttachmentLimits,
    /// Optional trusted Bot API server; defaults to Telegram. Never set from a request.
    pub api_url: Option<url::Url>,
    /// Enable only for a fresh database. Existing DefStudio tables are reused as-is.
    pub install_migrations: bool,
    client_builder: Option<Arc<ClientBuilder>>,
    secrets: HashMap<i64, String>,
}

impl Default for TelegraphConfig {
    fn default() -> Self {
        Self {
            default_parse_mode: Some(ParseMode::Html),
            attachment_limits: AttachmentLimits::default(),
            api_url: None,
            install_migrations: false,
            client_builder: None,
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

    /// Customize the SDK-owned HTTP client using a trusted application callback.
    /// The adapter reapplies its redirect, Referer, retry and total-timeout policy afterward.
    pub fn configure_http_client<F>(&mut self, configure: F)
    where
        F: Fn(reqwest::ClientBuilder) -> reqwest::ClientBuilder + Send + Sync + 'static,
    {
        self.client_builder = Some(Arc::new(configure));
    }

    pub(crate) fn build_client(&self, credential: String) -> Result<crate::Telegraph, crate::InvalidRequest> {
        let builder = teloxide_core::net::default_reqwest_settings();
        let builder = match &self.client_builder {
            Some(configure) => configure(builder),
            None => builder,
        };
        let mut client = crate::Telegraph::try_with_builder(credential, builder)?;
        if let Some(url) = &self.api_url {
            validate_api_url(url).map_err(|_| crate::InvalidRequest::new("Invalid Telegraph API endpoint"))?;
            client.bot = client.bot.set_api_url(url.clone());
        }
        Ok(client
            .default_parse_mode(self.default_parse_mode)
            .with_attachment_limits(self.attachment_limits.clone()))
    }

    fn validate(&self) -> laravel::Result<()> {
        if let Some(url) = &self.api_url {
            validate_api_url(url)?;
        }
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

fn validate_api_url(url: &url::Url) -> laravel::Result<()> {
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(laravel::Error::msg("Invalid Telegraph API endpoint"));
    }
    Ok(())
}

type HandlerFuture = Pin<Box<dyn Future<Output = laravel::Result<()>> + Send>>;
type Handler = dyn Fn(WebhookContext) -> HandlerFuture + Send + Sync;

#[derive(Clone)]
pub(crate) struct WebhookHandler(pub(crate) Arc<Handler>);

#[derive(Default)]
pub struct TelegraphServiceProvider {
    handler: Option<WebhookHandler>,
    commands: bool,
}

impl TelegraphServiceProvider {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register the package's five console commands explicitly.
    pub fn with_commands(mut self) -> Self {
        self.commands = true;
        self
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
        if self.commands {
            crate::commands::register(app);
        }
        if app.config().section::<TelegraphConfig>().install_migrations {
            app.migrations().add(telegraph_migrations());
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
