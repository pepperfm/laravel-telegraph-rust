# Laravel Telegraph

A Laravel Rust integration layer over `teloxide-core`, with fluent conveniences for common Telegram operations. Telegraph does not implement a separate Telegram Bot API client.

Inspired by [DefStudio Telegraph](https://github.com/defstudio/telegraph), the original PHP package for Laravel.

[![Crates.io](https://img.shields.io/crates/v/laravel-telegraph)](https://crates.io/crates/laravel-telegraph)
[![docs.rs](https://img.shields.io/docsrs/laravel-telegraph)](https://docs.rs/laravel-telegraph)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Looking for the Go adapter? See [Laravel Telegraph for Go](https://github.com/pepperfm/laravel-telegraph-go) ([Go Packages](https://pkg.go.dev/github.com/pepperfm/laravel-telegraph-go)).

## Installation

```bash
cargo add laravel-telegraph@1.3.0
```

Declared minimum Rust version: 1.99. The tested dependency set is Laravel Rust and Queue 0.7.0, teloxide-core 0.13.0 and reqwest 0.12.28. PostgreSQL is used for persisted bots and chats; native Database and Redis queues are tested. Standalone sending does not require a database. Telegraph 1.3.0 targets Laravel Rust 0.7.x. For Laravel Rust 0.3.x pin Telegraph to `=1.2.0`; applications on Laravel Rust 0.2.x must pin Telegraph to `=1.1.0`, and applications on Laravel Rust 0.1.x to `=1.0.1`. Registry availability depends on separate crates.io publication. Only the exact dependency set listed here is validated. See [installation](docs/installation.md) for the exact validation environment.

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
| Advanced | Polls, quizzes, inline results, invoices, shipping/pre-checkout, Stars, games and business connections, subject to SDK limitations |
| Laravel | Bot/chat models, opt-in migrations and console commands, native notification channel |

Native Telegram types are available through `telegram_types`. Use `bot.sdk()` and the native `teloxide_core::requests::Requester` trait for operations without a fluent wrapper. Native calls bypass adapter validation and error conversion.

## SDK boundary

Telegraph follows teloxide-core, not the latest Bot API independently. The tested SDK is 0.13.0 (Bot API 9.1). Rich Messages, button styles and icons, direct-message topic/permission fields, newer poll fields and several mismatched SDK signatures are not supported by this adapter. See [capabilities and limitations](docs/capabilities.md) for the precise list, native access and security responsibilities. We do not maintain a parallel Bot API implementation.

## Documentation

- [Installation](docs/installation.md)
- [Usage guide](docs/usage.md)
- [Capabilities and limitations](docs/capabilities.md)
- [Security and operational boundaries](docs/security.md)
- [Upgrade guide](docs/upgrade.md)
- [Compatibility and implementation evidence](docs/compatibility.md)
- [API reference](https://docs.rs/laravel-telegraph)
- [Changelog](CHANGELOG.md)

## Development

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
python3 scripts/test-local.py
```

The test runner requires PostgreSQL CLI tools and redis-server. It creates disposable PostgreSQL and Redis instances, uses mock Telegram requests, and builds and runs a separate consumer CLI. Never point tests at application data.

## License

[MIT](LICENSE)
