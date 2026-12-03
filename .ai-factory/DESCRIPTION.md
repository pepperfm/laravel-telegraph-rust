# Описание проекта

## Назначение

laravel-telegraph — небольшая Rust-библиотека интеграции Telegram Bot API с Laravel Rust, с собственным публичным API. Первоначальный потребитель — StreamsPanel (SP-Rust). Цель M0 — покрыть требуемые SP операции без переноса продуктовой логики в пакет и без собственной реализации Bot API.

## Стек

- Rust edition 2024, MSRV 1.99.
- Laravel Rust и laravel-rust-queue 0.1.4; PostgreSQL и штатный ORM/Notifications.
- teloxide-core 0.13 с rustls — транспорт и типы Telegram.
- serde/serde_json, thiserror, url, subtle.
- Tokio и Wiremock для тестирования. Python 3 и локальные PostgreSQL CLI для изолированных интеграционных тестов.
- Cargo, Rustfmt, Clippy. Проверки только локальные.

## Функциональность

- Fluent API: сообщения HTML/Markdown/plain, фото, reply, удаление клавиатуры, документы, стикеры, удаление сообщений, chat action, меню Mini App.
- Регистрация/удаление webhook, проверка per-bot secret, типизированные обновления и разбор команд.
- Service Provider, typed config, модели ботов и чатов, опциональные миграции для новых установок.
- Нативный Notification Channel с явной адресацией stored/direct chat, получением токена при доставке и классификацией ошибок.

## Ограничения

Не менять рабочую схему SP и его исходники. Не копировать SDK, ORM, очередь, диспетчер или retry engine. Не обещать exactly-once. Авторизация команд, idempotency, политика неизвестных чатов и бизнес-логика остаются в приложении. Секреты не помещать в URL webhook, Debug модели и payload очереди. Не запускать тесты на production.

## Состояние

M0 реализован и проверен (19 обычных + 2 интеграционных теста), коммит d3e691d. Реальный Telegram, Redis Worker и подключение библиотеки непосредственно к SP пока не проверены. M0 не означает полной совместимости с DefStudio Telegraph. Публичный README на английском, внутренний AI-контекст на русском.

M1 реализован локально: typed PendingRequest, расширенное форматирование, edit/inline edit, batch/business operations и media. 31 тест + 2 compile-fail doctests, внешний consumer и полный локальный gate PASS. Не опубликовано; самостоятельное ревью перед коммитом.

M1 review: добавлена согласованная зависимость imagesize 0.15.0 для автоматической проверки размеров локальных изображений. Checked *_file API использует AttachmentLimits; raw InputFile остаётся SDK escape hatch.

M2 supported subset implemented locally: native keyboard builders and markup, strict legacy CallbackData codec, callback answers. Style support blocked by SDK; M2 not fully complete.

M3 implemented: explicit handler registry, 23 native update types, strict webhook parsing, webhook lifecycle and native single-batch polling. Full gate passed; M2 style capability remains blocked.

M4 management implemented with verified demotion, native chat photo deletion recovery and invite expiry clearing. Button styles and direct-message admin permissions are deferred to M6.

M5 implemented: bounded SDK file downloads, native Laravel disk storage and scoped expiring cache state, explicit model registration/lookup and credential rotation. Local full gate passed (75 tests, 2 doctests, 3 PG scenarios included). No schema changes; review pending.

M5 review fixes: writer-returning model mutations, writer identity/credential/queue reads, credential-safe default SDK transport, fallible client initialization and backend failure coverage. Both blocking regressions reproduced then passed. Full local gate: 77 tests + 2 doctests; re-review pending.

M5 second review fixes: accept only HTTP 200 without Content-Range and reject changed final URL; stream bounded bytes using the existing SDK HTTP client because native Download discards response status. Native GetFile remains unchanged. Preserve slash-separated path segments and configured endpoint prefix. Explicit identity lookups use one writer query, rejecting ambiguous legacy bot identities. Regression failed before fix and passed afterward; 79 unit/integration tests including 3 isolated PG scenarios, 2 doctests, external consumer, fmt/check/strict and extra Clippy/build/diff PASS. No live Telegram, physical replica, Redis or S3 validation. Caller-supplied SDK transport policy remains caller responsibility. Re-review pending.

M5 review passed and committed at ccb009b. M6 Tasks 27–30 supported subset locally verified: poll/quiz, all native inline results, invoices, shipping/pre-checkout, Stars, games and business connection lookup. 90 unit/integration tests including 3 isolated PostgreSQL scenarios, 2 doctests, full local gate PASS. Rich Messages/newer button and direct-message fields remain SDK gaps; Tasks 31–32 BLOCKED, M6 not complete. 30/42 tasks done; subset review pending. No new dependencies or schema changes.

M6 review fixes: common validation for native inline invoice content across result variants, correct Pay/Game markup selection, poll validation moved into poll.rs, typed Invoice/Game response fixtures, documented caller-owned personalized caching policy. Both regressions failed before fix and passed afterward. Full local gate PASS: 93 unit/integration tests including 3 isolated PG scenarios, 2 doctests, consumer, fmt/check/strict and extra Clippy/build/diff; no warnings. Tasks 31–32 remain BLOCKED by SDK limitations. Re-review pending; no live Telegram or payments.

M7: native opt-in console commands, masked credential input, validated trusted API URL and customizable SDK HTTP client, direct TelegraphRoute/TelegraphMessage notifications with unchanged job payload, native test fakes, compiled/built consumer example. Disposable PostgreSQL and Redis workers both verified; 100 test executions + 2 doctests, full local gate PASS. Redis feature is dev-only, direct reqwest stays 0.12. 36/42 tasks; M6 Tasks 31–32 blocked, M7 review pending.

2026-12-03: M7 review fixes accepted after full local gate (100 test executions + 2 doctests, consumer CLI smoke). User approved SDK-bound scope; unsupported SDK features excluded, not implemented. M8 public API/security/documentation audit and package verification under way. No version/tag/publication change.

M8 audit and documentation complete (Tasks 39–41). Final local candidate gate PASS: 100 unit/integration test executions (including five separately executed fresh/legacy/CLI/Redis scenarios), 2 doctests, isolated consumer CLI smoke, original and extended downstream API compile, fmt/check/strict and extra Clippy/build/rustdoc/diff; zero warnings. Cargo package --locked --offline --allow-dirty verified the candidate archive; required migration, source, license and docs included, agent metadata and consumer fixture excluded. No registry publication. Declared MSRV 1.99 is consistent with declared dependency MSRVs in the macOS ARM consumer graph; exact 1.99 compiler not tested. No dependency advisory scan/live Telegram/production verification. Version 1.0.0 approved; clean committed release archive verification follows.
41/42 items dispositioned including one excluded. Task 42 awaits clean committed release source and version approval.
