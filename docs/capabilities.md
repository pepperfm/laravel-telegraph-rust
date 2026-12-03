# Capability scope

[Previous: Usage](usage.md) · [Back to README](../README.md) · [Next: Security](security.md)

Laravel Telegraph is a Laravel Rust adapter over teloxide-core. It supplies convenient typed requests, Laravel models, authenticated webhooks, native notifications and console commands. It does not independently implement the Telegram Bot API, reproduce the PHP package's API, or promise that every native method has a fluent wrapper.

## Three capability levels

| Level | Meaning |
|---|---|
| Adapter | A documented Telegraph entry point with local validation and error conversion where applicable. |
| SDK-only | A method/type exists in teloxide-core but has no dedicated Telegraph wrapper. Access it using the native SDK. Its semantics, validation and raw error handling are the SDK's responsibility. |
| Unsupported | The tested SDK lacks a usable type or endpoint signature. No corresponding support is promised, even if the current Bot API supports it. |

### Native access

Add the compatible SDK dependency if you need its requester trait and setters directly:

~~~toml
teloxide-core = { version = "0.13", default-features = false, features = ["rustls"] }
~~~

~~~rust
use laravel_telegraph::Telegraph;
use teloxide_core::requests::Requester;

async fn native(bot: &Telegraph) -> Result<(), teloxide_core::RequestError> {
    let _ = bot.sdk().get_my_name().await?;
    Ok(())
}
~~~

Native types are re-exported as laravel_telegraph::telegram_types. The SDK call above is compiled by the separate consumer fixture. Native SDK calls bypass Telegraph's request checks and sanitized errors. The application must keep credentials, raw errors and payloads out of logs. Native access is not a promise of full Telegram API parity.

## Supported adapter areas

| Area | Examples |
|---|---|
| Messaging and media | Text/HTML/Markdown, replies, attachments, albums, edits, forward/copy, thread/business scope |
| Interactive controls | Inline/reply keyboards, strict callback encoding, callback answers |
| Updates | Authenticated bounded webhook, typed handlers, commands/actions, one-batch polling |
| Management | Bot/chat info, commands, menus, reactions, forum topics, invite links, members/admins |
| Files and state | Bounded downloads, Laravel disk storage, scoped cache state, bot/chat registration and rotation |
| Advanced interactions | Poll/quiz/stop, native inline results, invoice/link, shipping and pre-checkout, Stars refund/subscription link, games, business connection lookup |
| Laravel integration | Opt-in commands/migrations, existing schema, native notification and queue integration |

## Known limitations of the tested SDK

The tested version is teloxide-core 0.13.0 (the SDK documents Bot API 9.1). These are explicit exclusions from the intended release scope, not outstanding requirements for the adapter:

| Feature | Limitation |
|---|---|
| Rich Messages | No native rich-message, block, text or sendRichMessage payload types. |
| Button appearance | No style or icon_custom_emoji_id fields on native keyboard buttons. |
| Direct Messages | No direct_messages_topic_id routing field or can_manage_direct_messages administrator permission. |
| Polls | The checked native shape has one correct_option_id, 2–12 options and 5–600-second duration. Newer multiple-correct/options/media and longer intervals are not represented. Live server acceptance of the legacy shape is not verified. |
| Games | SetGameScore takes a positive u32 chat ID rather than the full signed Telegram ChatId. GetGameHighScores has an incorrect SDK output type (True rather than a list of scores); no high-score wrapper is claimed. |
| Payments | Native LabeledPrice uses u32, so negative discounts cannot be represented. Telegram and payment providers enforce currency-specific amounts and eligibility. |
| Business APIs | The adapter exposes supported scopes and connection lookup. Other usable SDK operations may be accessed natively; no blanket claim about business-account financial operations. |
| Local Bot API files | The checked downloader accepts relative slash-separated Telegram paths, not absolute local-server file paths. |

See the [SDK documentation](https://docs.rs/teloxide-core/0.13.0/teloxide_core/) and [Telegram Bot API changelog](https://core.telegram.org/bots/api-changelog). The historical inventory in [compatibility](compatibility.md) records detailed SDK signature evidence and narrowly scoped interoperability corrections. Future SDK upgrades require separate review of types, wire behavior, dependencies and compiler requirements. No alternate transport, synthetic rich-message types or automatic retry engine is planned to fill SDK gaps.

## Application and infrastructure boundaries

- Authorization, idempotency, domain behavior, payment fulfillment and refund decisions remain application responsibilities.
- The durable notification format is limited to explicit bot/chat identifiers and text. Arbitrary SDK requests, closures, files and payment operations are not automatically serialized or queued.
- PostgreSQL fresh and legacy schemas, Database and Redis workers, local disk and fake/memory cache have test evidence. S3, physical read replicas, live Telegram and real payments were not exercised.
- This is a local adapter compatibility claim, not end-to-end StreamsPanel parity or a guarantee of current live Bot API behavior.

## See Also

- [Usage](usage.md)
- [Security](security.md)
- [Compatibility evidence](compatibility.md)
