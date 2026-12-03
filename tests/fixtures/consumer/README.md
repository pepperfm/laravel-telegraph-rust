# Telegraph consumer and runnable example

This separate crate preserves the original 0.1 API compile fixture and contains a minimal runnable Laravel application in src/bin/telegraph-example.rs. It registers package console commands, a typed /start handler and a native queued notification. Use only a disposable database and a dedicated test bot when experimenting.

From the repository root:

~~~sh
cargo check --locked --manifest-path tests/fixtures/consumer/Cargo.toml --all-targets
cargo build --locked --manifest-path tests/fixtures/consumer/Cargo.toml --bin telegraph-example
~~~

Configure the ordinary Laravel environment for your own isolated application: APP_KEY, DB_CONNECTION=pgsql, DATABASE_URL and QUEUE_CONNECTION=database. Supply TELEGRAPH_BOT_ROW_ID (the database row ID of the bot; on a fresh installation the first row is normally 1) and TELEGRAPH_WEBHOOK_SECRET via trusted environment configuration, not command-line arguments. Set TELEGRAPH_INSTALL_MIGRATIONS=true only for a fresh database. Do not put credentials in the repository.

Run the example with:

~~~sh
cargo run --locked --manifest-path tests/fixtures/consumer/Cargo.toml --bin telegraph-example -- list
~~~

Use the same prefix before the following commands: migrate --force (fresh isolated database only), telegraph:bot:create --name Example, telegraph:chat:create 1 -100123 Channel, telegraph:webhook:info 1. Bot creation prompts for its credential without echo. Use your actual bot row ID and explicitly configured secret. Register a webhook only with an authorized test bot and an HTTPS URL for this application's route; start the application and its native queue worker intentionally. The sample /start handler queues a fixed greeting to the authenticated update's chat. It is not a production authorization or idempotency policy.

The example uses the database queue by default; applications wanting Redis should enable laravel-rust's native redis feature and configure a dedicated Redis connection. The package's own Redis tests use the dev-only feature and a disposable Redis process, not the consumer application's Redis. No live Telegram calls are made by compile checks or the repository test runner.
