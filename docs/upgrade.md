# Upgrade guide

[Previous: Security](security.md) · [Back to README](../README.md) · [Next: Compatibility](compatibility.md)

## From 0.1.0 or 0.2.0

The reviewed candidate preserves the original message/photo, document/sticker, chat action, menu, webhook, model and notification entry points. The separate consumer crate compiles representative published 0.1.0 calls. New typed builders return OperationResult where appropriate; the original direct methods retain their return types. The supported dependency versions and SDK limits are documented in [installation](installation.md) and [capabilities](capabilities.md).

The new provider commands are opt-in. Existing with_webhook and with_registry registration continue to work. Default HTML parse mode and the existing per-bot configuration are preserved. No new application schema or queue job format is required.

## Before updating

1. Back up the database and review the existing telegraph_bots and telegraph_chats schema. Do not enable package migrations on an existing installation.
2. Check Laravel Rust/Queue and teloxide-core resolution against the tested versions. Keep the compatible reqwest version if customizing the SDK client.
3. Compile your own application and run its integration tests. Validate the webhook route and per-bot secret configuration, handler authorization and update idempotency.
4. Review any from_bot or sdk() calls. The adapter disables retries/redirects/Referer by default; caller-supplied transports and native calls remain the application's responsibility.
5. Check native workers with the actual application configuration before deploying. Existing queued route/message serialization is unchanged; application code owns safe retry decisions.

## Behavior to review

- Model registration validates credential format and rejects duplicate Telegram bot identities without changing the existing schema. Rotation requires the same identity. Direct SQL writes must preserve the identity invariant. The database credential column remains plaintext.
- Newly checked request methods reject invalid input before HTTP. File downloads require a complete, bounded HTTP 200 response.
- Automatic HTTP retries are disabled, including after trusted client-builder customization. Ambiguous sends must not be automatically repeated.
- Invalid endpoints and invalid/duplicate per-bot webhook secrets fail configuration validation. Unsupported native SDK capabilities are explicitly outside this release's scope.
- For existing data and queues, test against a copy, not the live application. Roll back the application dependency if necessary; no package schema change is required for this upgrade.

## Versioning

Version 1.0.0 defines the stable adapter contract. The crate name remains laravel-telegraph; the GitHub repository is now pepperfm/laravel-telegraph-rust. Existing Cargo dependencies by crate name do not need a repository-name change. A stable version promises the documented adapter API, not a frozen or independent implementation of Telegram's changing Bot API. Future SDK upgrades and breaking API changes require explicit review and migration guidance.

## See Also

- [Installation](installation.md)
- [Capability scope](capabilities.md)
- [Security](security.md)
