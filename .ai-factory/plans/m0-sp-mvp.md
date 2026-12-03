# M0 — StreamsPanel compatibility

Goal: replace only the Telegram transport/integration layer, not SP behavior or database.
Reference: streams-panel app/Http/Webhooks/CustomWebhookHandler.php, app/Overrides/Telegraph/ChatModel.php, app/Notifications/Channels/TelegraphChannel.php, ScheduleNotificationSender, TwitchNotificationDeliveries, IncidentTelegramSender, SyncTelegramMiniAppMenuCommand.

## Tasks
- [x] Inventory SP calls and existing Rust models.
- [x] Create library with teloxide-core and a reusable bot client, HTML default, fluent message and photo requests.
- [x] Add document, sticker, delete, chat action, reply, keyboard removal, private/global menu buttons.
- [x] Add webhook registration/deletion, secret verification and explicit command parser.
- [x] Verify request contracts with local mock HTTP tests (including multipart, rate limiting, transport failures).
- [x] Integrate Laravel Rust 0.1.4: package registration/config, route and authenticated webhook dispatch, command handler interface; inspect exact APIs.
- [x] Add PostgreSQL model integration compatible with existing telegraph_bots and telegraph_chats, including custom type/from_user fields, relations and migration opt-in for fresh installs. No destructive changes to SP.
- [x] Add notification channel; serialize only route identifiers, resolve bot tokens at delivery time, distinguish rejected and ambiguous deliveries, test queue behavior.
- [x] Validate SP handler compatibility: start/release, unknown chats, callback/channel/member update contexts; all user-facing text and authorization remain in SP.
- [x] Verify with an SP-shaped fixture and cargo fmt/test/clippy; review before commit.

## Constraints
No SP changes in this milestone. No new transport, dispatcher framework, queue or retry engine; no automatic retries after ambiguous network failures. Never log tokens or accept token in webhook route. Keep Telegram authorization and app-specific policy separate. Preserve existing database and business behavior; no claim of full DefStudio compatibility.

## M0 verification
- All 10 implementation tasks complete. Independent aif-review is the next gate before committing.
- 17 regular tests pass; 2 PostgreSQL integration tests passed separately on disposable databases.
- Mock API contracts cover all required outbound operations, error classification, rate limits and multipart media.
- Existing-schema fixture covers application chat references, bot scoping, private commands, unknown chats, callback query, channel posts and membership updates; package migrations stay disabled.
- Real database queue worker: three deliveries, token rotation after enqueue, one successful delivery, two failed jobs without automatic retry, no remaining jobs; each API call observed once.
- Fresh-install migration and authenticated webhook fixture also pass.
- cargo fmt --all -- --check; cargo test --all-targets; cargo clippy --all-targets -- -D warnings all pass.
- Laravel Rust pinned to 0.1.4 to match SP-Rust; Rust minimum 1.99.
- Scope boundary: no changes to SP, no live Telegram or Redis-worker test. The SP business handlers themselves still need porting in SP; fixture checks adapter contracts, not complete application parity.

## Review fixes
- [x] Explicit stored/direct notification routes; worker test proves Telegram ID collision cannot select the stored row or wrong bot.
- [x] Sanitize dynamic SDK API errors, including parse-entities errors; regression tests cover redaction.
- [x] Reject malformed known webhook updates (400); acknowledge valid unsupported envelopes (204).
- [x] Add safe bot registration with format validation and duplicate credential regression.
- [x] Preserve typed DeliveryFailure while marking provider send failure terminal for the Laravel worker.
- [x] Add MIT LICENSE.
- Verification after fixes: 19 regular tests and 2 isolated PostgreSQL integration tests pass; fmt and clippy pass. Queue fixture now processes four jobs: two successes and two terminal failures. No changes to SP; no live Telegram or Redis-worker test. Independent re-review remains the gate before commit.
