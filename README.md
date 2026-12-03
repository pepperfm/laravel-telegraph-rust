# Laravel Telegraph

Fluent Telegram Bot API integration for Laravel Rust, powered by `teloxide-core`.

[![Crates.io](https://img.shields.io/crates/v/laravel-telegraph)](https://crates.io/crates/laravel-telegraph)
[![docs.rs](https://img.shields.io/docsrs/laravel-telegraph)](https://docs.rs/laravel-telegraph)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

## Installation

```bash
cargo add laravel-telegraph
```

Requires Rust 1.99+ and Laravel Rust 0.1. PostgreSQL is used for persisted bots, chats and Laravel notifications. Standalone sending does not require a database.

## Send a message

```rust
use laravel_telegraph::{Button, ChatId, Keyboard, OperationResult, Telegraph};

async fn send(token: &str, chat_id: i64) -> OperationResult<()> {
    let bot = Telegraph::new(token);
    let keyboard = Keyboard::new()
        .row([Button::action("Subscribe", "subscribe")?.param("id", 42)?])?
        .build()?;

    bot.chat(ChatId(chat_id))
        .html("<b>Stream is live!</b>")
        .reply_markup(keyboard)
        .send().await?;

    Ok(())
}
```

## Handle incoming updates

```rust
use laravel_telegraph::{HandlerRegistry, InvalidRequest, TelegraphServiceProvider};

fn provider() -> Result<TelegraphServiceProvider, InvalidRequest> {
    let mut handlers = HandlerRegistry::new();

    handlers.on_command("start", |ctx, _args| async move {
        // Handle /start.
        let _ = ctx;
        Ok(())
    })?;

    handlers.on_action("subscribe", |ctx, data| async move {
        // Authorize and handle the action.
        let _ = (ctx, data.get("id"));
        Ok(())
    })?;

    Ok(TelegraphServiceProvider::new().with_registry(handlers))
}
```

Register the provider with your Laravel application and configure a distinct webhook secret for each stored bot:

```rust,ignore
let telegraph = provider()?;
Application::configure()
    .with_providers(|providers| {
        providers.add(telegraph);
    })
    .with_config(|config, env| {
        if let Some(secret) = env.get::<String>("TELEGRAPH_WEBHOOK_SECRET") {
            config.section_mut::<TelegraphConfig>().set_webhook_secret(1, secret);
        }
    });
```

Register the webhook at `https://your-app.example/api/telegraph/1/webhook` with that secret. The route ID is the stored bot's primary key. For a fresh database, enable `TelegraphConfig::install_migrations`.

## Features

| Area | Available |
|---|---|
| Messaging | Text, media, albums, replies, edits, forward/copy, threads and business scope |
| Keyboards | Inline/reply builders, callback data, Web Apps, keyboard edits |
| Inbound | Commands, callback actions, typed update handlers, authenticated webhooks, polling |
| Management | Bot commands, menus, chat settings, reactions, forum topics, invite links and moderation |
| Files & state | Bounded downloads, Laravel disk storage, scoped expiring cache state |
| Laravel | Bot/chat registration and lookup, opt-in PostgreSQL migrations, native notification channel |

Native Telegram types are available through `telegram_types`; use `bot.sdk()` for lower-level requests.

## Documentation

- [Usage guide](docs/usage.md) — setup, examples, validation and operational details
- [API reference](https://docs.rs/laravel-telegraph)
- [Changelog](CHANGELOG.md)

Some newer Bot API fields (including button styles and direct-message admin permissions) are not yet exposed by the SDK.

## Development

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
python3 scripts/test-local.py
```

The test runner uses disposable PostgreSQL databases and mock Telegram requests. Never point it at application data.

## License

[MIT](LICENSE)
\n
Advanced interactions include native polls/quizzes, inline query results, invoices, shipping/pre-checkout answers, Stars refunds/subscription links, game sending/scores and business connection lookup. See [usage](docs/usage.md#advanced-interactions) and [compatibility](docs/compatibility.md) for checked combinations and pinned SDK gaps. Rich Messages and newer style/direct-message fields are not supported by the installed SDK.
