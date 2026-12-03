# laravel-telegraph

Fluent Telegram bot integration for Laravel Rust, inspired by [defstudio/telegraph](https://github.com/defstudio/telegraph).

Work in progress: v0.1.0 targets StreamsPanel, not the complete Telegraph API. Uses teloxide-core 0.13, Laravel Rust 0.1.4 and PostgreSQL.

## Direct client

```rust
use laravel_telegraph::prelude::*;

async fn notify(token: &str, chat_id: i64) -> Result<MessageId> {
    let telegraph = Telegraph::new(token);
    let message = telegraph.chat(ChatId(chat_id))
        .html("<b>Stream is live!</b>")
        .send().await?;
    Ok(message.id)
}
```

The default parse mode is HTML. Use `default_parse_mode(None)` for plain text and `InputFile::url`, `InputFile::file` or `InputFile::file_id` for media. Access the underlying SDK through `sdk()`.

## Laravel registration

```rust,ignore
use laravel::Application;
use laravel_telegraph::{TelegraphConfig, TelegraphServiceProvider};

Application::configure()
    .with_providers(|providers| {
        providers.add(TelegraphServiceProvider::new().with_webhook(handle_update));
    })
    .with_config(|config, env| {
        if let Some(secret) = env.get::<String>("TELEGRAPH_WEBHOOK_SECRET") {
            config.section_mut::<TelegraphConfig>().set_webhook_secret(1, secret);
        }
    });
```

The application's async `handle_update` takes `WebhookContext` and returns `laravel::Result<()>`. Without `with_webhook`, no route is registered.

The default route is `POST /api/telegraph/{bot_id}/webhook` (subject to API prefix). The ID is the primary key in `telegraph_bots`, not the Telegram bot ID. Configure a distinct secret per bot and pass it to `Telegraph::register_webhook`. Incorrect or missing secrets are rejected before database access or JSON decoding. Malformed supported updates return 400; valid envelopes with an unsupported update type return 204. Never place bot credentials in route URLs.

Use `context.command(bot_username)` to extract a command addressed to this bot, or inspect the typed `context.update.kind`. Authorization, unknown-chat policy, replay/idempotency and domain behavior remain in the application.

## Database

The models match the StreamsPanel tables. Credentials are read separately from public bot metadata at the point of use. Create bots with `TelegraphBot::register(token, Some(name)).await?` or provision them through application seeds. Registration checks the credential format, not live Telegram authorization.

For a **fresh** installation, enable `TelegraphConfig::install_migrations`. Leave it disabled when reusing existing tables.

```rust,ignore
let chat = TelegraphChat::find(chat_row_id).await?.ok_or_else(|| laravel::abort(404))?;
chat.client().await?.html("Hello").send().await?;
```

The optional `TelegraphConfig::api_url` selects a trusted alternative Bot API endpoint (e.g. a self-hosted server or test fixture). Defaults to Telegram; never populate it from user input.

## Notifications

The native `TelegraphChannel` accepts `TelegraphRoute::StoredChat { row_id }` for a persisted chat, or `TelegraphRoute::DirectChat { bot_id, chat_id }` for an explicit Telegram chat ID and database bot ID. Both carry only identifiers. Use `TelegraphMessage::new(text)`, implement Laravel's `Receives<TelegraphChannel>` and use `#[via(TelegraphChannel)]`. `DeliveryFailure::error` retains the typed delivery cause for synchronous error inspection.

Direct sends return typed errors. Queued Telegram send failures are terminal: the default Laravel backoff cannot guarantee safe retry after ambiguous delivery or respect arbitrary Telegram retry-after values. Deliberate rate-limit rescheduling belongs to the application. This is not an exactly-once guarantee; process crashes or queue redelivery can still duplicate a send.

## Tests

Run the complete local gate with `cargo fmt --all -- --check`, `cargo check --locked --all-targets`, `cargo clippy --locked --all-targets -- -D warnings`, and `python3 scripts/test-local.py`. The test runner requires PostgreSQL command-line tools and creates a disposable cluster. It does not use a running application database.

`cargo test --all-targets` runs unit and mock HTTP tests. Two ignored PostgreSQL tests require separate disposable databases. The first uses package migrations; the second requires an empty database, loads a legacy SP schema fixture, and runs an actual database queue worker. Both use mock Telegram requests; do not point them at an application database.

```sh
TELEGRAPH_TEST_DATABASE_URL=postgres://.../telegraph_fresh cargo test --test laravel -- --ignored
TELEGRAPH_TEST_DATABASE_URL=postgres://.../telegraph_legacy cargo test --test sp_compat -- --ignored
```

Development plans are kept locally; project architecture and rules are available in .ai-factory/.
