# Changelog

## 1.0.1

- Add crates.io search keywords, categories, documentation and README metadata.
- Link to the Go adapter and its package documentation.
- No changes to the public API, dependencies or runtime behavior.

## 1.0.0 — 2026-12-03

- Add bounded file downloads, native disk storage, scoped cache state and model lookup/credential rotation.
- Add native polls, inline query results, invoices, Stars, games and business connection conveniences within the SDK boundary.
- Add opt-in native CLI commands, trusted HTTP configuration, direct native notifications and isolated Database/Redis worker coverage.
- Disable automatic HTTP retries as well as redirects and Referer in adapter-built clients; preserve caller-controlled native SDK access.
- Document the SDK capability boundary and operational limitations, installation and upgrade procedures. No new application schema or queue format.

Unsupported SDK features are excluded from the release scope, not implemented. See docs/capabilities.md. The crate name remains laravel-telegraph; the repository is now pepperfm/laravel-telegraph-rust.

## 0.2.0 — 2026-12-03

- Extended fluent messaging, media uploads, albums, replies, scoped operations, edits and batch requests.
- Inline and reply keyboard builders with strict callback data and keyboard editing.
- Typed command/action/event registry, authenticated bounded webhooks and single-batch polling.
- Bot commands, menus, chat settings, reactions, forum topics, invite links and member administration.
- Demotion verifies the resulting member status. Chat photo deletion handles the SDK's boolean response mismatch.
- Existing 0.1.0 entry points, database schema and notification routing retained.

Button styles and direct-message administrative flags are deferred until supported by the SDK.

## 0.1.0

Initial Telegram client, Laravel service provider, stored bot/chat models, webhooks and native notification channel.
