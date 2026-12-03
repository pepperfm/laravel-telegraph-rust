# Roadmap — laravel-telegraph

> Самостоятельная Rust-библиотека интеграции Telegram с Laravel Rust, использующая teloxide-core вместо повторной реализации Telegram Bot API.

## Целевая область

Собственный типизированный API, удобные builders и нативная интеграция с Laravel Rust. Сторонние реализации используются как источник идей, а не обязательный контракт совместимости. Поддерживаемые возможности определены roadmap и публичной документацией.

## Milestones

- [x] **M0 — Foundation / StreamsPanel MVP** — Fluent text/photo/document/sticker, chat actions, deletion, menu, authenticated webhook, команды, модели и opt-in PostgreSQL migrations, native notification channel, safe errors. Опубликовано 0.1.0, тег 0.1.0; 21 тест (19 обычных + 2 PostgreSQL). Не заявлять end-to-end SP parity или live Telegram/Redis verification.

- [x] **M1 — Message & attachment API** — завершить обычные операции сообщений и вложений: MarkdownV2, silent/protected, previews, reply, edit text/caption/media, batch deletion, forwarding/copy/pin, thread/business scope; voice/audio/video/video note/animation, albums, location/contact/venue/dice, thumbnails и загрузка из поддерживаемых SDK источников. Приёмка: typed fluent API, проверенные payload/multipart и ошибки, отсутствие регрессий M0. Не создавать альтернативный HTTP transport.

- [x] **M2 — Keyboards & interactive controls** — inline и reply builders, rows/chunk, изменение и удаление кнопок, URL/action/params, WebApp/login/inline switch/copy text/style перенесён в M6, запрос контакта/геолокации/poll/quiz, force reply и настройки reply keyboard; keyboard replacement/deletion и callback answer. Приёмка: round-trip markup, безопасная кодировка callback data и лимиты Telegram, тесты совместимости существующих сообщений.

- [x] **M3 — Inbound updates & handlers** — удобный слой обработчиков команд, callback actions и typed events поверх существующего WebhookContext и Laravel routing/DI. Обработать сообщения, edited/channel/business updates, реакции, poll, membership, join requests, inline queries и payment events в пределах SDK. Настраиваемые unknown chat/command/action и error policies, извлечение аргументов, корректная адресация и auth hooks; webhook registration/debug/allowed updates, webhook reply и polling с явным конфликтом webhook. Приёмка: сценарии маршрутизации, malformed/unknown/replay/auth tests, без dynamic PHP method invocation и обязательного durable state; прикладная авторизация остаётся у потребителя.

- [x] **M4 — Bot, chat & community management** — bot/chat info, profile photos, registered commands, menu info, title/description/photo, reactions, leave, forum topics, invite links, members/admins, ban/restrict/promote/demote и permissions, join request moderation. Приёмка: bot/chat/thread scopes и typed privileges, тесты wire contracts; не дублировать SDK enums/DTO. Direct-message admin permission перенесено в M6.

- [x] **M5 — Files & persistence ergonomics** — file info/download/store, безопасная работа с local bytes/path и filenames, scoped bot/chat/user state, удобные модели и регистрация чатов. Оценить нативные Laravel filesystem/cache APIs вместо копирования PHP StorageDriver; определить поддерживаемые backend и lifecycle явно. Приёмка: изоляция bot/chat/user, безопасные пути, отсутствие утечки credentials, fresh/legacy DB tests; изменения схемы только после согласования, no automatic migrations on existing DB.

- [x] **M6 — Advanced Telegram interactions** — polls/quizzes, inline query results, games, invoice/pre-checkout/payment/refund Stars, business-specific operations и rich messages/rich blocks/rich text, которые реально поддерживает выбранный SDK. Приёмка: типизированные builders/re-exports, validation и fixtures для каждой заявленной возможности. SDK gaps (например, возможные новые rich message, button style, business APIs) сначала подтвердить по версии; не обещать поддержку без проверки и не реализовывать собственный протокол. Обновление SDK — отдельное обоснованное решение. 2026-12-03: пользователь согласовал границы; отсутствующие в SDK возможности исключены из текущего релиза, не реализованы.

- [x] **M7 — Laravel package ergonomics & testing** — нативные команды создания bot/chat, установки/удаления/debug webhook, configurable providers/handlers, notifications и queued dispatch с безопасным resolving credentials, test fakes/assertions для requests/files/keyboards/polls/webhooks и documented extension points. Приёмка: installable example app, command/DI integration, изолированные PostgreSQL и Redis worker сценарии при наличии соответствующего драйвера; никакого дублирования framework facilities и обязательного retry engine.

- [ ] **M8 — API audit & stable release** — аудит собственного публичного API, заявленных возможностей, безопасности, документации и упаковки. Приёмка: подтверждение тестами, явные ограничения, semver и стабильные контракты. Live Telegram smoke tests только с отдельным тестовым ботом и разрешением. Решение о 1.0 после аудита.

## Общие gates

Каждый milestone получает отдельный локальный aif-plan, source inventory, SDK/framework capability check и проверяемые acceptance criteria. Сначала переиспользовать нативный SDK, затем минимальный ergonomic adapter. Не копировать PHP DTO, dynamic facade/macros, dump/dd, произвольный withEndpoint/withData, storage drivers или тестовые реализации, когда есть нативный аналог. PHP-only возможности оценивать как semantic equivalent либо documented exclusion; возможность raw SDK access сохраняется.

Не ломать публичный API 0.1.0 без явного решения, не менять existing bot/chat schema и queue contracts самовольно. Не менять SP, не добавлять product-specific поведение. Не помещать секреты в URL, Debug, logs, jobs. Не обещать exactly-once; различать отказ API и неопределённый исход. При конфликте с текущим SDK/framework зафиксировать gap и варианты; не маскировать его зелёными тестами.

Локальный quality gate из AGENTS.md/RULES.md на каждом этапе; никаких CI, hooks или новых инструментов без согласования. Release tags без префикса v, Cargo version соответствует тегу; релиз по готовности milestone, не механически по номеру M. Планы остаются в gitignore.

## Completed

| Milestone | Дата |
|---|---|
| M0 — Foundation | 2026-12-03 |
| M1 — Message & attachment API | 2026-12-03 |
| M2 — Keyboards & interactive controls | 2026-12-03 |
| M3 — Inbound updates & handlers | 2026-12-03 |
| M4 — Bot, chat & community management | 2026-12-03 |
| M5 — Files & persistence ergonomics | 2026-12-03 |
| M6 — Advanced interactions (approved SDK subset) | 2026-12-03 |
| M7 — Laravel package ergonomics & testing | 2026-12-03 |

## Next

M6 accepted within approved SDK scope (Task 31 documented exclusion, not implementation). M7 accepted after review fixes. M8 Tasks 39–41 complete; final candidate local gate PASS (100 test executions + 2 doctests, 0 warnings), archive verification PASS with --allow-dirty. 41/42 items dispositioned including one excluded. Task 42 remains open only for clean committed release archive verification and version approval. No publication performed.

Future roadmap: reconsider Rich Messages, button styles/icons, direct-message routing/admin flags, newer polls and game/payment signature gaps only after verified native teloxide support. No independent Bot API implementation.
