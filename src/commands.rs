use crate::{ChatId, TelegraphBot, TelegraphConfig};
use laravel::console::{Console, command};

pub(crate) fn register(app: &mut laravel::container::Registrar) {
    app.commands().discover(env!("CARGO_CRATE_NAME"));
}

/// Register a bot using a masked credential prompt.
#[command("telegraph:bot:create")]
pub async fn create_bot(#[arg(long)] name: Option<String>, console: &mut Console) -> laravel::Result<()> {
    let credential = console
        .password("Telegram bot credential")
        .required(true)
        .await
        .map_err(|_| laravel::Error::msg("A secure interactive credential is required"))?;
    let bot = TelegraphBot::register(&credential, name.as_deref()).await?;
    console.line(format!("Registered bot row {}", bot.id));
    Ok(())
}

/// Register a Telegram chat under an existing bot row.
#[command("telegraph:chat:create")]
pub async fn create_chat(
    bot_id: i64,
    #[arg(allow_negative_numbers = true)] chat_id: i64,
    name: String,
    #[arg(long)] chat_type: Option<String>,
    console: &mut Console,
) -> laravel::Result<()> {
    let bot = find_bot(bot_id).await?;
    let chat = bot
        .register_chat(ChatId(chat_id), &name, chat_type.as_deref(), None)
        .await?;
    console.line(format!("Registered chat row {}", chat.id));
    Ok(())
}

/// Set a webhook using the bot's configured secret.
#[command("telegraph:webhook:register")]
pub async fn register_webhook(
    bot_id: i64,
    webhook_url: String,
    #[arg(long)] force: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let url = url::Url::parse(&webhook_url).map_err(|_| laravel::Error::msg("Invalid webhook URL"))?;
    if url.scheme() != "https"
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(laravel::Error::msg(
            "Webhook URL must use HTTPS without credentials, query or fragment",
        ));
    }
    let config = laravel::config();
    let secret = config
        .section::<TelegraphConfig>()
        .secret(bot_id)
        .ok_or_else(|| laravel::Error::msg("Webhook secret is not configured for this bot"))?;
    let bot = find_bot(bot_id).await?;
    if !force
        && !console
            .confirm(format!(
                "Register or replace webhook for bot row {bot_id} at {} (path hidden)?",
                url.origin().ascii_serialization()
            ))
            .default(false)
            .await?
    {
        return Ok(1);
    }
    bot.client()
        .await?
        .set_webhook(url, secret)
        .map_err(|error| laravel::Error::msg(error.to_string()))?
        .send()
        .await
        .map_err(operation_error)?;
    console.success("Webhook registered.");
    Ok(0)
}

/// Remove a webhook without dropping pending updates.
#[command("telegraph:webhook:unregister")]
pub async fn unregister_webhook(bot_id: i64, #[arg(long)] force: bool, console: &mut Console) -> laravel::Result<u8> {
    let bot = find_bot(bot_id).await?;
    if !force
        && !console
            .confirm(format!("Remove webhook for bot row {bot_id}?"))
            .default(false)
            .await?
    {
        return Ok(1);
    }
    bot.client()
        .await?
        .delete_webhook_request()
        .drop_pending_updates(false)
        .send()
        .await
        .map_err(operation_error)?;
    console.success("Webhook removed.");
    Ok(0)
}

/// Show safe webhook status without printing the URL or raw Telegram error.
#[command("telegraph:webhook:info")]
pub async fn webhook_info(bot_id: i64, console: &mut Console) -> laravel::Result<()> {
    let info = find_bot(bot_id)
        .await?
        .client()
        .await?
        .webhook_info()
        .send()
        .await
        .map_err(operation_error)?;
    console.line(format!("Webhook configured: {}", info.url.is_some()));
    console.line(format!("Pending updates: {}", info.pending_update_count));
    Ok(())
}

async fn find_bot(id: i64) -> laravel::Result<TelegraphBot> {
    if id <= 0 {
        return Err(laravel::Error::msg("Expected a positive bot row ID"));
    }
    TelegraphBot::query()
        .use_write_connection()
        .find(id)
        .await
        .map_err(|_| laravel::Error::msg("Could not resolve Telegraph bot"))?
        .ok_or_else(|| laravel::Error::msg("Telegraph bot not found"))
}

fn operation_error(error: crate::OperationError) -> laravel::Error {
    laravel::Error::msg(error.to_string())
}
