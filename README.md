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

From a Git checkout, run the complete local gate with `cargo fmt --all -- --check`, `cargo check --locked --all-targets`, `cargo clippy --locked --all-targets -- -D warnings`, and `python3 scripts/test-local.py`. The test runner requires PostgreSQL command-line tools and creates a disposable cluster. It does not use a running application database. The complete gate includes a separate consumer crate excluded from crates.io archives; in an unpacked registry archive use `cargo test --locked` instead.

`cargo test --all-targets` runs unit and mock HTTP tests. Two ignored PostgreSQL tests require separate disposable databases. The first uses package migrations; the second requires an empty database, loads a legacy SP schema fixture, and runs an actual database queue worker. Both use mock Telegram requests; do not point them at an application database.

```sh
TELEGRAPH_TEST_DATABASE_URL=postgres://.../telegraph_fresh cargo test --test laravel -- --ignored
TELEGRAPH_TEST_DATABASE_URL=postgres://.../telegraph_legacy cargo test --test sp_compat -- --ignored
```

Development plans are kept locally; project architecture and rules are available in .ai-factory/.

## Extended message and attachment API

The existing `message()`, `document().await` and `sticker().await` APIs are unchanged. Message builders support MarkdownV2, silent delivery, content protection, reply parameters and explicit UTF-16 entities. Selecting entities replaces the parse mode, and selecting a parse mode replaces explicit entities. Advanced `reply_parameters()` selects a checked builder returning `OperationResult`; the original `reply_to()` and `send()` signatures remain unchanged.

```rust
use laravel_telegraph::{ChatId, MessageId, Telegraph};

let bot = Telegraph::new("BOT_TOKEN");
let chat = bot.chat(ChatId(123));
chat.markdown_v2("*Hello*")
    .silent()
    .protected()
    .reply_to(MessageId(7))
    .send()
    .await?;
chat.text("https://example.com").without_preview().send().await?;
```

Use `text()` for text-only link preview options. The existing `message().photo(...)` builder remains available. Typed attachment requests expose only their supported options; captions supplied directly on new attachment requests are plain unless a parse mode or entities are selected explicitly.

```rust
use laravel_telegraph::{InputFile, ParseMode};

chat.document_request(InputFile::file("report.pdf"))
    .caption("<b>Report</b>")
    .parse_mode(ParseMode::Html)
    .silent()
    .send()
    .await?;
chat.voice(InputFile::file("voice.ogg")).send().await?;
```

Chat edits return the native `Message`, whereas inline edits return the native `True`. Inline media editing accepts `RemoteMedia` (Telegram file ID or URL), not a new local upload.

```rust
use laravel_telegraph::{FileId, RemoteMedia};

chat.edit(MessageId(7), "Updated").send().await?;
bot.inline_message("inline-message-id")
    .edit_media(RemoteMedia::photo(FileId("existing-file-id".into())).caption("Updated"))
    .send()
    .await?;
```

Use `forward_from` / `copy_from` with an explicit source chat. Native batch operations and media groups validate their cardinality (forward/copy batches also require increasing message IDs; albums require compatible media types) before constructing a request. Construction errors use `InvalidRequest`. New typed/scoped operations return `OperationResult`, whose `OperationError` wraps either a local validation error or the existing sanitized Telegram `Error`. The published 0.1.0 methods retain their original return types. No implicit retry is added.

Forum threads and business connections use distinct SDK types. A scoped request never mutates the original chat. Unsupported scope/operation combinations are unavailable or rejected during construction or before sending. Business requests reject reply-keyboard removal, cross-chat replies, and explicit false allow_sending_without_reply before HTTP. Telegram still validates permissions and whether a particular destination accepts a scope combination. The full compatibility inventory is in [docs/compatibility.md](docs/compatibility.md).

### Checked local attachments

`AttachmentLimits` uses configurable upstream-style file size, photo aspect ratio/dimension sum, and thumbnail dimension/extension limits. Configure it through `TelegraphConfig::attachment_limits` for model-resolved clients or `Telegraph::with_attachment_limits` for standalone clients.

```rust
use laravel_telegraph::{ChatId, OperationResult, Telegraph};

async fn send_document(bot: &Telegraph) -> OperationResult<()> {
    let chat = bot.chat(ChatId(123));
    chat.document_file("report.pdf")?
        .thumbnail(chat.attachment_limits().thumbnail("preview.jpg")?)
        .caption("Report")
        .send().await?;
    chat.photo_file("photo.png")?.send().await?;
    Ok(())
}
```

All eight local attachment types have checked `*_file` methods on Chat and ScopedChat. For album or edit media, pass a checked `InputFile` from `attachment_limits()` to the native media builder. The helpers read a bounded snapshot of a trusted regular file, and `imagesize` probes photo/thumbnail dimensions automatically. This is header inspection, not full image decoding. Prepare files off async executor threads if needed. Raw SDK `InputFile` methods remain available for existing file IDs, URLs, streams and caller-managed uploads; their contents are opaque and are not inspected automatically. Use checked local-path methods when enforcing local policy. Do not pass untrusted filesystem paths.

## Keyboards and callback data

Inline and reply keyboard builders produce the native teloxide markup types. For a legacy Telegraph action use a strict, ordered codec (for example `action:subscribe;id:42`), not JSON. Raw callbacks remain available separately.

```rust
use laravel_telegraph::{Button, ChatId, Keyboard, OperationResult, Telegraph};

async fn send_choices(bot: &Telegraph) -> OperationResult<()> {
    let keyboard = Keyboard::new()
        .row([
            Button::action("Subscribe", "subscribe")?.param("id", 42)?,
            Button::url("Website", "https://example.com".parse().map_err(|_| laravel_telegraph::InvalidRequest::new("Invalid URL"))?)?,
        ])?
        .build()?;
    bot.chat(ChatId(123))
        .message("Choose an option")
        .reply_markup(keyboard)
        .send().await?;
    Ok(())
}
```

`CallbackData::decode` validates the legacy format and exposes `action()`, `get(key)` and ordered fields. It rejects ambiguous separators, duplicate keys, missing actions and data outside 1–64 UTF-8 bytes. The codec is not authorization: handlers must independently authorize every action and parameter.

`row()` preserves explicit row boundaries; `buttons()` packs consecutive additions together by percentage width (default 100), `chunk()` explicitly regroups them and `flatten()` creates one button per row. `replace()` / `delete()` operate on all matching labels and repack weighted additions. Replacement inherits the previous width unless explicitly specified. Explicit row groups stay separate; a wider replacement can split its own group. Equal default row widths use exact integer ratios rather than floating-point rounding. `from_markup()` retains native rows; RTL reverses each row at build time. This intentionally avoids PHP floating-point width packing and mutation of unrelated layout.

`ReplyKeyboard` supports text, contact, location, regular poll, quiz and Web App buttons, plus persistent/resize/one-time/selective options and 1–64-character placeholders. `reply_markup()` accepts native inline/reply keyboard, force reply or keyboard removal. Choosing another markup replaces the previous selection. Known Business restrictions and malformed markup are checked before HTTP; Telegram still decides chat-type-specific eligibility and authorization. Albums do not expose markup.

Use `chat.replace_keyboard(message_id, markup)` / `chat.delete_keyboard(message_id)` or the equivalents on `bot.inline_message(inline_id)` for previously sent inline markup. `bot.answer_callback(CallbackQueryId(id))` supports text, alert, URL and cache time without requiring a message ID. Payment/game buttons are rejected by ordinary send/edit operations before HTTP; dedicated endpoint support belongs to M6.

Button style is not exposed: the pinned and current published teloxide-core 0.13.0 has no style field. Full M2 parity remains open until an SDK-supported implementation or an explicitly approved exclusion is available.
