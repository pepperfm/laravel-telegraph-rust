# Roadmap — laravel-telegraph

> Самостоятельная идиоматическая Rust-библиотека для Laravel Rust с функциональным паритетом DefStudio Telegraph, использующая teloxide-core вместо повторной реализации Telegram Bot API.

## Целевая область

Базовый эталон — DefStudio Telegraph v1.73.0, revision `805168482dd754126d89eefb2ee4c397aaa3a63b` (локально установленный upstream, composer.lock и исходники vendor/defstudio/telegraph). Это зафиксированная версия для сравнения, не утверждение о последнем релизе upstream. Исходная реализация SP используется только как историческая проверка M0; дальнейший roadmap не зависит от бизнес-логики SP.

Паритет означает достижимые сценарии, корректные запросы и результаты, а не идентичность PHP-синтаксиса, Facade, reflection, DTO и magic methods. Нативные типы, builders, Result, async, ORM, контейнер, команды, очереди и тестовые механизмы Rust предпочтительнее буквального порта. SDK escape hatch не считается реализацией удобного Telegraph API сам по себе.

## Milestones

- [x] **M0 — Foundation / StreamsPanel MVP** — Fluent text/photo/document/sticker, chat actions, deletion, menu, authenticated webhook, команды, модели и opt-in PostgreSQL migrations, native notification channel, safe errors. Опубликовано 0.1.0, тег 0.1.0; 21 тест (19 обычных + 2 PostgreSQL). Не заявлять end-to-end SP parity или live Telegram/Redis verification.

- [x] **M1 — Message & attachment API** — завершить обычные операции сообщений и вложений: MarkdownV2, silent/protected, previews, reply, edit text/caption/media, batch deletion, forwarding/copy/pin, thread/business scope; voice/audio/video/video note/animation, albums, location/contact/venue/dice, thumbnails и загрузка из поддерживаемых SDK источников. Приёмка: typed fluent API, проверенные payload/multipart и ошибки, отсутствие регрессий M0. Не создавать альтернативный HTTP transport.

- [ ] **M2 — Keyboards & interactive controls** — inline и reply builders, rows/chunk, изменение и удаление кнопок, URL/action/params, WebApp/login/inline switch/copy text/style при поддержке SDK, запрос контакта/геолокации/poll/quiz, force reply и настройки reply keyboard; keyboard replacement/deletion и callback answer. Приёмка: round-trip markup, безопасная кодировка callback data и лимиты Telegram, тесты совместимости существующих сообщений.

- [ ] **M3 — Inbound updates & handlers** — удобный слой обработчиков команд, callback actions и typed events поверх существующего WebhookContext и Laravel routing/DI. Обработать сообщения, edited/channel/business updates, реакции, poll, membership, join requests, inline queries и payment events в пределах SDK. Настраиваемые unknown chat/command/action и error policies, извлечение аргументов, корректная адресация и auth hooks; webhook registration/debug/allowed updates, webhook reply и polling с явным конфликтом webhook. Приёмка: сценарии маршрутизации, malformed/unknown/replay/auth tests, без dynamic PHP method invocation и обязательного durable state; прикладная авторизация остаётся у потребителя.

- [ ] **M4 — Bot, chat & community management** — bot/chat info, profile photos, registered commands, menu info, title/description/photo, reactions, leave, forum topics, invite links, members/admins, ban/restrict/promote/demote и permissions, join request moderation. Приёмка: bot/chat/thread scopes и typed privileges, тесты wire contracts; не дублировать SDK enums/DTO.

- [ ] **M5 — Files & persistence ergonomics** — file info/download/store, безопасная работа с local bytes/path и filenames, scoped bot/chat/user state, удобные модели и регистрация чатов. Оценить нативные Laravel filesystem/cache APIs вместо копирования PHP StorageDriver; определить поддерживаемые backend и lifecycle явно. Приёмка: изоляция bot/chat/user, безопасные пути, отсутствие утечки credentials, fresh/legacy DB tests; изменения схемы только после согласования, no automatic migrations on existing DB.

- [ ] **M6 — Advanced Telegram interactions** — polls/quizzes, inline query results, games, invoice/pre-checkout/payment/refund Stars, business-specific operations и rich messages/rich blocks/rich text, которые реально поддерживает выбранный SDK. Приёмка: типизированные builders/re-exports, validation и fixtures для каждой заявленной возможности. SDK gaps (например, возможные новые rich message, button style, business APIs) сначала подтвердить по версии; не обещать поддержку без проверки и не реализовывать собственный протокол. Обновление SDK — отдельное обоснованное решение.

- [ ] **M7 — Laravel package ergonomics & testing** — нативные команды создания bot/chat, установки/удаления/debug webhook, configurable providers/handlers, notifications и queued dispatch с безопасным resolving credentials, test fakes/assertions для requests/files/keyboards/polls/webhooks и documented extension points. Приёмка: installable example app, command/DI integration, изолированные PostgreSQL и Redis worker сценарии при наличии соответствующего драйвера; никакого дублирования framework facilities и обязательного retry engine.

- [ ] **M8 — Parity audit & stable release** — закрыть матрицу upstream v1.73.0 по каждому публичному capability: native wrapper, native equivalent, deliberately SDK-only, deferred/unsupported с причиной. Сверить DTO/handler variants, реальное покрытие API и примеры миграции с PHP; публичный rustdoc/README на английском, installation/upgrade guide, package archive check, semver и стабильность контрактов. Приёмка: все целевые возможности доказаны тестами либо явно исключены с согласованным обоснованием; реальные Telegram smoke tests только с отдельным тестовым ботом и разрешением. Решение о 1.0 после аудита, не заранее.

## Общие gates

Каждый milestone получает отдельный локальный aif-plan, source inventory, SDK/framework capability check и проверяемые acceptance criteria. Сначала переиспользовать нативный SDK, затем минимальный ergonomic adapter. Не копировать PHP DTO, dynamic facade/macros, dump/dd, произвольный withEndpoint/withData, storage drivers или тестовые реализации, когда есть нативный аналог. PHP-only возможности оценивать как semantic equivalent либо documented exclusion; возможность raw SDK access сохраняется.

Не ломать публичный API 0.1.0 без явного решения, не менять existing bot/chat schema и queue contracts самовольно. Не менять SP, не добавлять product-specific поведение. Не помещать секреты в URL, Debug, logs, jobs. Не обещать exactly-once; различать отказ API и неопределённый исход. При конфликте с текущим SDK/framework зафиксировать gap и варианты; не маскировать его зелёными тестами.

Локальный quality gate из AGENTS.md/RULES.md на каждом этапе; никаких CI, hooks или новых инструментов без согласования. Release tags без префикса v, Cargo version соответствует тегу; релиз по готовности milestone, не механически по номеру M. Планы остаются в gitignore.

## Completed

| Milestone | Дата |
|---|---|
| M0 — Foundation / StreamsPanel MVP | 2026-12-03 |
| M1 — Message & attachment API | 2026-12-03 |

## Next

M2 supported subset (Tasks 9–11) implemented; full local gate passed. Re-review before commit. Task 12 and full M2 remain open because teloxide-core 0.13.0 does not support button styles. M3 independent tasks may proceed after approval, without marking M2 fully complete.
