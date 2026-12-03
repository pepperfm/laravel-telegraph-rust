use laravel::{Application, notification};
use laravel_telegraph::{HandlerRegistry, TelegraphConfig, TelegraphMessage, TelegraphRoute, TelegraphServiceProvider};
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut registry = HandlerRegistry::new();
    if registry
        .on_command("start", |context, _| async move {
            if let Some(chat) = context.chat() {
                let route = TelegraphRoute::DirectChat {
                    bot_id: context.bot.id,
                    chat_id: chat.id.0,
                };
                notification::to(&route)
                    .queue(TelegraphMessage::new("Hello from Telegraph!"))
                    .await?;
            }
            Ok(())
        })
        .is_err()
    {
        eprintln!("Could not configure example command");
        return ExitCode::FAILURE;
    }
    Application::configure()
        .with_providers(|providers| {
            providers.add(TelegraphServiceProvider::new().with_commands().with_registry(registry));
        })
        .with_config(|config, env| {
            let config = config.section_mut::<TelegraphConfig>();
            config.install_migrations = env.get("TELEGRAPH_INSTALL_MIGRATIONS").unwrap_or(false);
            let bot_id: i64 = env.require("TELEGRAPH_BOT_ROW_ID");
            let webhook_secret: String = env.require("TELEGRAPH_WEBHOOK_SECRET");
            config.set_webhook_secret(bot_id, webhook_secret);
        })
        .run()
}
