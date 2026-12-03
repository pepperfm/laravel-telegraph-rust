# Usage guide

[Previous: Installation](installation.md) · [Back to README](../README.md) · [Next: Capabilities](capabilities.md)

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

The models use the package's existing bot and chat schema. Credentials are read separately from public bot metadata at the point of use. Create bots with `TelegraphBot::register(token, Some(name)).await?` or provision them through application seeds. Registration checks the credential format, not live Telegram authorization.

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

From a Git checkout, run the complete local gate with `cargo fmt --all -- --check`, `cargo check --locked --all-targets`, `cargo clippy --locked --all-targets -- -D warnings`, and `python3 scripts/test-local.py`. The test runner requires PostgreSQL command-line tools and redis-server, and creates disposable instances of both. It does not use application services. The complete gate includes a separate consumer crate excluded from crates.io archives; in an unpacked registry archive use `cargo test --locked` instead.

`cargo test --all-targets` runs unit and mock HTTP tests. Ignored PostgreSQL tests require disposable databases. The Laravel tests use package migrations; the separate legacy schema test runs Database and Redis queue workers on distinct databases. The CLI integration is also run against a separate fresh database. All use mock Telegram requests; do not point them at an application database.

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

Forum threads and business connections use distinct SDK types. A scoped request never mutates the original chat. Unsupported scope/operation combinations are unavailable or rejected during construction or before sending. Business requests reject reply-keyboard removal, cross-chat replies, and explicit false allow_sending_without_reply before HTTP. Telegram still validates permissions and whether a particular destination accepts a scope combination.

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

Inline and reply keyboard builders produce the native teloxide markup types. For a structured callback action use a strict, ordered codec (for example `action:subscribe;id:42`), not JSON. Raw callbacks remain available separately.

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

`CallbackData::decode` validates the action format and exposes `action()`, `get(key)` and ordered fields. It rejects ambiguous separators, duplicate keys, missing actions and data outside 1–64 UTF-8 bytes. The codec is not authorization: handlers must independently authorize every action and parameter.

`row()` preserves explicit row boundaries; `buttons()` packs consecutive additions together by percentage width (default 100), `chunk()` explicitly regroups them and `flatten()` creates one button per row. `replace()` / `delete()` operate on all matching labels and repack weighted additions. Replacement inherits the previous width unless explicitly specified. Explicit row groups stay separate; a wider replacement can split its own group. Equal default row widths use exact integer ratios rather than floating-point rounding. `from_markup()` retains native rows; RTL reverses each row at build time. Layout uses exact integer ratios and does not mutate unrelated groups.

`ReplyKeyboard` supports text, contact, location, regular poll, quiz and Web App buttons, plus persistent/resize/one-time/selective options and 1–64-character placeholders. `reply_markup()` accepts native inline/reply keyboard, force reply or keyboard removal. Choosing another markup replaces the previous selection. Known Business restrictions and malformed markup are checked before HTTP; Telegram still decides chat-type-specific eligibility and authorization. Albums do not expose markup.

Use `chat.replace_keyboard(message_id, markup)` / `chat.delete_keyboard(message_id)` or the equivalents on `bot.inline_message(inline_id)` for previously sent inline markup. `bot.answer_callback(CallbackQueryId(id))` supports text, alert, URL and cache time without requiring a message ID. Payment/game buttons are rejected by ordinary send/edit operations before HTTP; dedicated endpoint support belongs to M6.

Button style is not exposed: the pinned and current published teloxide-core 0.13.0 has no style field. Button styles are deferred to a later milestone; the current keyboard API does not expose them.

## Inbound handlers, webhook lifecycle and polling

Build a registry and register it in the Laravel provider:

```rust
use laravel_telegraph::{HandlerRegistry, InvalidRequest, TelegraphServiceProvider};

fn provider() -> Result<TelegraphServiceProvider, InvalidRequest> {
    let mut registry = HandlerRegistry::new();
    registry.bot_username(41, "example_bot")?;
    registry.on_command("start", |ctx, arguments| async move {
        let _ = (ctx.update.id, arguments);
        Ok(())
    })?;
    registry.on_action("subscribe", |ctx, data| async move {
        let _ = (ctx.bot.id, data.get("id"));
        Ok(())
    })?;
    registry.on_message(|ctx, message| async move {
        let _ = (ctx.sender(), message.text());
        Ok(())
    })?;
    registry.fallback(|ctx, reason| async move {
        let _ = (ctx.update.id, reason);
        Ok(())
    })?;
    Ok(TelegraphServiceProvider::new().with_registry(registry))
}
```

All 23 SDK event variants have explicit native handlers. Registered commands and strict legacy callback actions take priority over native event handlers, then the optional fallback; unhandled updates are acknowledged by default. Wrong-target commands never invoke the registered command handler, but can reach the ordinary message handler/fallback. Raw callback handlers receive non-legacy data and inline callbacks without a chat. Registration rejects duplicate/invalid names. User authorization, domain errors and replay/idempotency are application responsibilities; handler errors are propagated, not automatically retried. The stored bot ID and Telegram sender/chat identities are distinct. sender() returns the SDK's user field, which may be a compatibility placeholder. Check sender_chat() for the actual chat actor in messages, anonymous reactions and poll answers; chat() is the conversation, and callback senders are not the authors of the original message. The registry uses the same Laravel request scope as `with_webhook`.

The provider keeps the existing POST route and secret configuration. Its internal handler checks a single secret header before reading the bounded body, then validates the JSON envelope before bot lookup/dispatch. The local cap is 2 MiB; Laravel's outer LimitBody/proxy limits may reject earlier. Malformed known updates (including duplicate envelope keys) return 400, an oversized request 413, wrong/missing secret 404, and valid unknown event types 204 without a database lookup, as before. Known updates for a missing bot return 404. The public legacy Bytes handler remains callable and applies the same validation after extraction. `decode_update` is a bounded parser, not authentication.

```rust
# use laravel_telegraph::{AllowedUpdate, OperationResult, Telegraph};
# async fn example(bot: &Telegraph, url: url::Url, secret: &str) -> OperationResult<()> {
bot.set_webhook(url, secret)?
    .allowed_updates([AllowedUpdate::Message, AllowedUpdate::CallbackQuery])
    .max_connections(20)
    .drop_pending_updates(false)
    .send().await?;
let info = bot.webhook_info().send().await?;
if info.url.is_some() {
    bot.delete_webhook_request().drop_pending_updates(false).send().await?;
}
let batch = bot.poll_updates().offset(1).limit(100).timeout(12).send().await?;
# let _ = batch;
# Ok(()) }
```

The previous `register_webhook` and `delete_webhook` methods retain their signatures. The new registration builder supports certificate uploads, IP address, connection count and explicit pending-update disposal. `answer_callback` and `answer_pre_checkout` are outbound Bot API methods (not synchronous webhook response payloads).

Polling returns one batch in SDK order, checks webhook info first and never removes a webhook itself; Telegram handles races after the preflight. Offset is supplied by the caller; a higher offset acknowledges prior updates, and negative offsets explicitly discard older queued updates. Advance only after successful application processing, using checked conversion to i32 for the next offset. Cancellation is dropping the future; no global loop or durable state. The standard SDK client has a 17-second deadline; this adapter reserves five seconds, so its long poll timeout is at most 12 seconds. For a caller-created Bot, long polling requires `with_polling_http_timeout` declaring the actual configured total deadline (it does not reconfigure the client). Short polling can work without that declaration. No timeout is silently clamped.

SDK 0.13 quirks: deleted business message integer IDs are converted to native MessageId values, including recovery from retained raw polling error events. The webhook compatibility parser rejects duplicate known fields directly from the original JSON. Polling receives the SDK's already-parsed error value, so duplicates collapsed by the SDK cannot be recovered. Malformed reactions/poll answers without an actor are guarded before webhook deserialization; an unwind during native polling is contained and mapped to a sanitized InvalidResponse. The existing process panic hook may still run; panic=abort builds cannot catch unwinds. Known undecodable updates or ambiguous retained error envelopes fail the whole polling batch; no offset is advanced by the library. Unknown well-formed error envelopes remain available as native UpdateKind::Error, and the registry uses UnknownEvent for fallback or acknowledges them when no fallback is registered. For manual investigation of a malformed batch, the native SDK remains available; any deliberate skip/offset advance is an application decision. No live Telegram integration was performed.

## Bot and community management

Management methods return typed SDK results via PendingRequest. Use the existing Telegraph and unscoped Chat; no thread or Business scope is silently discarded. Native types are available through telegram_types.

```rust
use laravel_telegraph::{ChatId, OperationResult, Telegraph};
use laravel_telegraph::telegram_types::{BotCommand, BotCommandScope, ChatPermissions, UserId};

async fn manage(bot: &Telegraph) -> OperationResult<()> {
    bot.set_commands([BotCommand::new("start", "Start")])
        .scope(BotCommandScope::Default)
        .language_code("en")
        .send().await?;
    let chat = bot.chat(ChatId(-123));
    let topic = chat.create_forum_topic("Discussion").send().await?;
    chat.close_forum_topic(topic.thread_id).send().await?;
    let invite = chat.create_invite_link()
        .name("Members")
        .member_limit(10)
        .send().await?;
    chat.revoke_invite_link(invite.invite_link).send().await?;
    chat.restrict_member(UserId(123), ChatPermissions::SEND_MESSAGES)
        .send().await?;
    Ok(())
}
```

- Bot info: get_me; set/get/delete_commands with native scope and language; user_profile_photos with offset and limit.
- Menu: get_menu_button and set_menu on Telegraph (default) or Chat (private). The original set_menu_button().web_app() API remains unchanged.
- Chat: info, member_count, set_title, set_description, set_photo / set_photo_file, leave; set_reaction (empty list clears), react_with_emoji and react_with_custom_emoji. Checked local photos reuse existing attachment limits; raw SDK uploads are not inspected.
- Forum topics: create/edit/close/reopen/delete with explicit native ThreadId; edit accepts an empty custom emoji ID to remove the icon.
- Invite links: export_invite_link replaces the existing primary link; create/edit/revoke are separate operations. Editing applies only to bot-created non-primary links; Telegram enforces existing remote state. The adapter rejects conflicting join-request/member-limit options and invalid name/limit bounds.
- Members: member, administrators, ban/unban, restrict, promote/demote, set_permissions, approve/decline join requests. Unban defaults to only_if_banned=true, and revoke_messages is explicit. ChatPermissions is a complete native bitset, not a patch. Unset rights are encoded according to SDK rules; can_manage_topics=false is explicitly encoded. Independent chat permissions default to true to prevent implied grants; the caller can explicitly override. Promotion setters preserve absent vs false; demotion clears SDK-supported flags and verifies the resulting member status. Telegram still enforces actual admin rights and permission implications.

The fallible expire_at(unix_seconds) and until(unix_seconds) setters accept positive u32 Unix timestamps via the SDK's UntilDate type; edit expiry additionally accepts zero. Omit a date on creation/ban for an unbounded interval. On an edit, an explicit zero expiration timestamp is supported; omitted expiry is not specified in the payload. To prevent accidental permanent bans/restrictions, a supplied until must be between 30 seconds and 366 days in the future at send time. Telegram can still apply its own clock-dependent rules.

SDK 0.13 limitations: button styles and direct-message administrator permissions are deferred. The `delete_photo().await` method uses the native SDK transport and recovers only a strict successful boolean response from its known result-type mismatch; other errors remain errors. No retries.

`demote_member(user).await` clears the SDK-supported administrative flags and checks the resulting member identity and status. A failed verification does not undo the preceding mutation; concurrent changes remain possible. No guarantee about future status or unsupported privileges is made.

Use `edit_invite_link(link).expire_at(0)?` to explicitly send a zero expiration timestamp. Omit the option when not specifying a new value; Telegram decides the remote result. Positive timestamps use the SDK date type. No live Telegram integration was performed.

## File downloads and scoped state

Use a native Telegram FileId or metadata from file_info. Downloads are bounded in memory (20 MiB and 30 seconds by default); the limit is enforced against both the metadata and the bytes received. The timeout is an upper bound covering Telegram requests, not a subsequent disk write. The default SDK client also has a 17-second per-request timeout, which may expire sooner. The byte limit applies to downloaded file content, not the SDK-buffered getFile JSON response. Missing size metadata uses the SDK's sentinel and is checked against the actual byte limit. The adapter requires HTTP 200, rejects partial responses (including Content-Range), and checks the declared length and streamed bytes before any disk write. File metadata uses native GetFile; downloading reuses the SDK HTTP client because its download helper does not expose the HTTP status. Nested file paths preserve their slash-separated segments under the configured API prefix. Local Bot API absolute file paths are not supported by this adapter.

~~~rust,ignore
use laravel_telegraph::{DownloadLimits, FileId};

let id = FileId("telegram-file-id".into());
let info = bot.file_info(id.clone()).await?;
let bytes = bot.download_file_path(&info, DownloadLimits::default()).await?;

let disk = laravel::storage::disk("local")?;
bot.store_file(id, &disk, "reports/report.pdf", DownloadLimits::default()).await?;
~~~

Telegraph::new and the stored-model client disable automatic HTTP retries, redirects and automatic Referer headers to avoid leaking credentials in Telegram URLs. Use Telegraph::try_new for fallible HTTP client initialization. When supplying a Bot through from_bot, configure its HTTP client to reject redirects and disable retries and Referer yourself; its endpoint and transport configuration must be trusted.

The destination must be a caller-authorized, disk-relative path, not an untrusted Telegram filename. Storage uses the selected Laravel disk's replacement and confinement semantics. A failed download never writes the destination. Local disk writes replace existing files atomically, reject traversal through external directory symlinks, and replace a final-component symlink without following it; the caller must keep the disk root trusted. S3 or other configured disks use their native semantics and feature configuration; those backends have not been integration-tested here. Never use public disks for sensitive documents without an explicit access policy.

### Model registration

~~~rust,ignore
use laravel_telegraph::{ChatId, TelegraphBot};

let bot = TelegraphBot::register(token, Some("My bot")).await?;
let chat = bot.register_chat(ChatId(-100123), "Channel", Some("channel"), None).await?;
let updated = chat.update_metadata("New name", Some("channel"), None).await?;
let existing = bot.find_chat(ChatId(-100123)).await?;
let by_telegram_id = TelegraphBot::find_by_telegram_id(123).await?;
bot.rotate_token(new_token).await?;
~~~

Model find uses the database primary key; find_by_telegram_id resolves Telegram identity (chat lookup also requires a database bot ID). Registration is explicit, never performed by inbound dispatch; duplicate registration fails without changing metadata. PostgreSQL serializes package registrations of the same bot identity; the existing unique token and bot/chat constraints remain unchanged. Direct database writers must maintain the same identity invariant; ambiguous legacy bot identities return an error. Credential rotation accepts only the existing Telegram identity; clients already constructed retain their old credential, while future resolutions and queued sends read the current credential from the writer, bypassing read replicas. Registration and metadata updates return the written row directly; explicit Telegram identity lookups use one writer query and return an error for ambiguous legacy bot identities. Rotation does not validate the token with Telegram.

### Expiring state

~~~rust,ignore
use laravel_telegraph::{ChatId, StateScope};

let cache = laravel::cache::store("memory")?;
let scope = StateScope::Chat { bot_id: bot.id, chat_id: ChatId(-100123) };
scope.put(&cache, "step", 2_u32, 600).await?;
let step = scope.get::<u32>(&cache, "step").await?;
scope.forget(&cache, "step").await?;
~~~

Choose the native Laravel repository explicitly. Bot scopes use the database bot ID, chat scopes add the Telegram chat ID, and user scopes add the Telegram user ID within that chat. Keys accept ASCII letters, digits, dot, underscore and hyphen (1–100 bytes); TTL is 1 second to 365 days. Use only non-secret keys and values. The memory backend is process-local; other configured repositories follow Laravel's backend, expiration and eviction semantics. This is cache state, not durable workflow storage, and no new tables, custom drivers, or automatic state deletion on model removal are introduced. Application-specific persistent state, concurrency control and cleanup belong to the application.

## Advanced interactions

### Polls and quizzes

~~~rust,ignore
let sent = chat.poll("Choose a language", ["Rust", "Go", "PHP"])
    .quiz(0)
    .explanation("The first option is correct")
    .anonymous(false)
    .open_period(60)
    .send().await?;
let result = chat.stop_poll(sent.id).send().await?;
~~~

Regular polls support multiple answers; quiz mode accepts one zero-based correct index. The checked adapter validates the Bot API 9.1 shape: 1–300 characters in the question, 2–12 options of 1–100 characters, a plain explanation up to 200 characters and two line feeds, and a 5–600 second open period or an absolute close_at (Unix seconds), but not both. The SDK documentation's older 10-option limit is stale; the official 9.1 changelog increased it to 12. Native InputPollOption supports custom emoji entities; explicit offsets are validated against UTF-16 boundaries. Question and explanation are plain text in this adapter; the SDK remains available for more formatting. Polls support the appropriate thread/business fields; business sendPoll does not accept reply markup. StopPoll is a message-target operation, not a thread-target operation.

This is the pinned SDK's wire shape, not the current Bot API's complete poll feature set: newer correct_option_ids, additional media, voting options and extended duration are not exposed. Live acceptance of legacy quiz fields by the current Telegram server has not been verified.

### Inline queries

~~~rust,ignore
use laravel_telegraph::telegram_types::{
    InlineQueryId, InlineQueryResultArticle, InputMessageContent, InputMessageContentText,
};

let result = InlineQueryResultArticle::new(
    "article-1",
    "Article",
    InputMessageContent::Text(InputMessageContentText::new("Contents")),
);
bot.answer_inline_query(InlineQueryId("query-id".into()), [result.into()])
    .personal(true)
    .cache_time(0)
    .next_offset("")
    .send().await?;
~~~

All 20 variants of the native InlineQueryResult enum are accepted, including cached variants and games. Use native constructors and fields for result-specific details. The adapter checks query ID, unique 1–64-byte result IDs, at most 50 results, a 64-byte offset, valid result-button parameters, and endpoint-compatible inline markup. The results button supports a private-chat start parameter or HTTPS Web App through the native enum. Per-media constraints and Telegram-side authorization remain SDK/server responsibilities. Use HandlerRegistry::on_inline_query for typed inbound events. Native InputMessageContent::Invoice is validated with the same invoice rules regardless of the outer result variant, even without custom markup. If markup is supplied, Pay must be its first button; normal text/media results still reject Pay. For personalized invoices, use personal(true).cache_time(0) so that an order payload or customer-specific price is not shared through Telegram query caching. The application owns the caching policy, authorization and fulfillment; the adapter cannot infer whether a result is personalized. Do not include provider credentials or personal data in result IDs, visible text or logs.

### Payments and games

~~~rust,ignore
use laravel_telegraph::{LabeledPrice, Seconds, UserId, TelegramTransactionId};
use laravel_telegraph::telegram_types::{InlineKeyboardButton, InlineKeyboardMarkup};

chat.invoice("Product", "Description", "order-123", "XTR", [LabeledPrice::new("Product", 100)])
    .reply_markup(InlineKeyboardMarkup::new([[InlineKeyboardButton::pay("Buy")]]))
    .send().await?;

let link = bot.invoice_link("Subscription", "Access", "order-456", "XTR", [LabeledPrice::new("Month", 100)])
    .subscription_period(Seconds::from_seconds(2_592_000))
    .send().await?;

// Only after authenticating the customer and verifying the original charge:
bot.refund_star_payment(UserId(123), TelegramTransactionId("charge-id".into()))?
    .send().await?;
~~~

Use native unsigned integer LabeledPrice amounts in minor currency units, or whole Stars for XTR. Negative discounts are not representable in the pinned SDK. The adapter checks uppercase three-letter currency code syntax (not a dynamic list of supported currencies), positive invoice total, lengths, and provider/Stars/tip/shipping combinations; currency-specific amounts and provider eligibility are checked by Telegram. Stars require a single price and no non-empty provider token. A non-Stars invoice requires a provider credential supplied only at the point of use; never serialize it into jobs or log native payloads. Invoice links support the native 30-day Stars subscription and business link fields. Pre-checkout and shipping answers require explicit approval or error text and use the existing typed inbound registry. No payment is automatically approved, refunded or fulfilled. Applications own order authorization, charge matching, idempotency, fulfillment and retries.

Game and invoice buttons must be the first button and are only accepted on the dedicated endpoint (or a native inline game/invoice result). The ordinary message API still rejects both. Game sending supports the native thread/business fields, with no business reply markup. Chat game scores are restricted to positive u32 chat IDs because of the pinned SDK signature; inline scores support inline IDs. GetGameHighScores has an incorrect SDK output type and is not wrapped. The business_connection method returns the native BusinessConnection. More business-specific methods remain available through sdk(), subject to native capabilities and caller authorization.

### SDK gaps

The currently inspected release is teloxide-core 0.13.0 (Bot API 9.1). Rich messages/blocks/text, newer button style and icon fields, direct-message topic IDs and administrator permissions, and newer poll fields cannot be faithfully represented in this version. No unsupported fields or alternate protocol implementation are provided.

## Laravel console and test ergonomics

Enable the package's console commands explicitly:

~~~rust,ignore
providers.add(
    TelegraphServiceProvider::new()
        .with_commands()
        .with_registry(registry),
);
~~~

The webhook route still requires a handler/registry, and migrations remain opt-in. The console commands operate on database row IDs (bot ID and stored-chat ID), not Telegram bot identities:

| Command | Behavior |
|---|---|
| telegraph:bot:create --name Example | Masked interactive credential prompt; registers bot metadata and prints only its row ID. No credential argument or unattended default. |
| telegraph:chat:create 1 -100123 Channel --chat-type channel | Creates a chat under the specified bot; duplicates fail. |
| telegraph:webhook:register 1 https://example.com/api/telegraph/1/webhook | Uses the configured per-bot secret; explicit HTTPS URL, no credentials/query/fragment. Confirm the bot row ID and target origin (the path is hidden), or explicitly pass --force. |
| telegraph:webhook:unregister 1 | Confirm the bot row ID for removal or explicitly pass --force. Preserves pending updates. |
| telegraph:webhook:info 1 | Shows whether a webhook is configured and the pending count; omits its raw URL and last error. |

Declined confirmations and failures return a nonzero exit code. Noninteractive creation fails rather than reading a credential from argv or a default. Configure a handler and the matching webhook secret before registering this package's route. Console commands never install schema automatically.

### SDK HTTP customization

TelegraphConfig::api_url is a trusted application setting, validated at boot and client construction. It must be an HTTP(S) URL with a host and without userinfo, query or fragment. HTTP is for a trusted local/private Bot API deployment or test fixture; use HTTPS across untrusted networks. Do not select an endpoint using request data.

The native client builder may be customized without bypassing the adapter's default transport policy:

~~~rust,ignore
config.section_mut::<TelegraphConfig>().configure_http_client(|builder| {
    builder.user_agent("my-application")
});
~~~

The callback receives the SDK's reqwest 0.12 ClientBuilder. Application-controlled proxy/TLS options may be supplied through it, not from end-user input. The adapter reapplies the 17-second total timeout, rejects redirects, and disables automatic retries and Referer after the callback. A trusted callback must not manually add sensitive headers, disable TLS verification or configure untrusted proxies. The callback never receives the bot credential; credential lookup still happens against the writer for each delivery. Direct Telegraph::from_bot remains the caller's trusted escape hatch.

### Native notifications and test fakes

A TelegraphRoute itself is now a native notifiable, and TelegraphMessage is also a native notification. No new durable job format is introduced:

~~~rust,ignore
use laravel::notification;
use laravel_telegraph::{TelegraphMessage, TelegraphRoute};

let route = TelegraphRoute::StoredChat { row_id: 42 };
notification::to(&route).send(TelegraphMessage::new("Immediate")).await?;
notification::to(&route)
    .queue(TelegraphMessage::new("Deferred"))
    .on_queue("notifications")
    .await?;
~~~

The existing application-defined Receives<TelegraphChannel> and notification implementations remain valid. Workers resolve bot credentials at delivery time. Missing destinations and invalid route IDs are terminal failures; Telegram refusals and ambiguous transport/response errors are not retried automatically by this adapter. Database/infrastructure errors before sending remain framework errors. General deferred SDK operations (especially files, arbitrary endpoints, refunds and closures) are not serialized into the queue. An additional durable job format requires an explicit design decision.

In a Laravel application test, use the framework's notification fake:

~~~rust,ignore
let fake = laravel::notification::fake();
laravel::notification::to(&route)
    .queue(TelegraphMessage::new("Queued"))
    .await?;
fake.assert_sent_to_where::<TelegraphMessage>(&route, |sent| {
    sent.queued() && sent.message::<TelegraphChannel>().is_some_and(|m| m.text == "Queued")
});
~~~

Fakes are application-scoped. Use native Laravel storage::fake for disk writes, cache memory stores for scoped state, app.post for webhook HTTP/authentication, and native Rust assertions for keyboards/polls. For wire-level Telegram request/response tests, use a per-test Wiremock server through the trusted API URL or a caller-configured Bot. Laravel's HTTP-client fake does not intercept teloxide's reqwest client. No second fake transport or public fake SDK is shipped. Never send live Telegram requests from the test suite.

## See Also

- [Installation](installation.md)
- [Capability scope](capabilities.md)
- [Security](security.md)
