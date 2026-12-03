# Changelog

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
