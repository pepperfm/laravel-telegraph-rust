# Архитектура laravel-telegraph

## Выбранный подход

Компактная модульная библиотека с разделением технических обязанностей (упрощённая layered architecture). Проект уже имеет плоскую структуру Rust-модулей и не содержит самостоятельного бизнес-домена. Сохраняем существующую организацию; DDD, микросервисы, дополнительные абстрактные репозитории и самостоятельные адаптеры транспорта не нужны.

## Структура

| Модуль | Ответственность |
|---|---|
| src/lib.rs | Публичный API и re-export типов |
| src/client.rs | Telegraph, Chat, ScopedChat, MenuRequest; вызовы SDK |
| src/message.rs | Fluent builder MessageRequest и отправка |
| src/request.rs | Typed PendingRequest над SDK, безопасное преобразование ошибок и endpoint-specific setters |
| src/operations.rs | Text, forward/copy/delete/pin и business operations |
| src/attachments.rs | Typed file and non-file media, albums |
| src/attachment_limits.rs | Checked local attachment policy, bounded snapshot, automatic imagesize header probing |
| src/edit.rs | Edit operations, InlineMessage, RemoteMedia |
| src/error.rs | Безопасные типизированные ошибки SDK |
| src/webhook.rs | Разбор команд, валидация и сравнение секретов |
| src/inbound.rs | HTTP webhook, декодирование и вызов обработчика |
| src/provider.rs | Service Provider, typed config, регистрация маршрута и миграций |
| src/models.rs | Laravel ORM, метаданные бота, получение credentials и chat client |
| src/notification.rs | Нативная доставка Notifications и терминальные ошибки |
| database/migrations/ | Опциональная схема для новой установки |
| tests/ | Unit/HTTP и PostgreSQL fixtures |
| tests/fixtures/consumer/ | Независимый consumer crate для compile compatibility 0.1.0 |
| docs/compatibility.md | Инвентаризация pinned upstream, SDK capabilities, evidence |
| scripts/test-local.py | Полностью локальный тестовый runner |

## Направление зависимостей

Приложение → публичные типы библиотеки → transport SDK / Laravel Rust. client/message используют teloxide-core и Error; transport не обращается к ORM и контейнеру. models создают transport client, notification использует models и client. inbound связывает модели, проверку секретов и обработчик приложения, зарегистрированный provider. Никакой продуктовой логики или зависимостей на SP в библиотеке.

## Потоки

Исходящая доставка: StoredChat по row_id либо DirectChat по bot_id и Telegram chat_id → разрешение credentials из базы → Telegraph/Chat → SDK → результат или Error. Нативный queued delivery сохраняет исходную типизацию в DeliveryFailure и помечает ошибки отправки терминальными; не гарантирует exactly-once. Не добавлять автоматические повторы без явного согласования.

Входящий webhook: per-bot secret → проверка envelope → типизированный Update → загрузка бота → обработчик приложения. Повреждённые известные обновления получают 400, корректные неизвестные типы 204. Авторизация и replay/idempotency принадлежат приложению.

ScopedChat отделяет thread/business scope от исходного Chat. MessageRequest и typed PendingRequest передают thread/business scope только в поддерживаемые SDK payloads; несовместимые операции отсутствуют либо отклоняются при построении/до HTTP. CheckedMessageRequest сохраняет старый unscoped MessageRequest; OperationError объединяет local validation и Error для новых операций. InlineMessage и RemoteMedia отделяют inline IDs и удалённые файлы от chat/message targets и локальных загрузок.

## Persistence и безопасность

telegraph_bots и telegraph_chats совместимы со схемой SP; токен отсутствует в публичной модели. Миграции по умолчанию выключены. Новые поля/таблицы и изменения внешних контрактов требуют согласования. Не выводить сырой ответ SDK или секреты. Сохранять отдельные понятия database ID и Telegram ID.

## Тестирование

Unit-тесты для команд и классификации; Wiremock для HTTP-контрактов; отдельные свежая и legacy PostgreSQL базы, штатный database queue worker. Проверки из AGENTS.md обязательны. Не считать fixture доказательством end-to-end parity SP. Расширять структуру только при появлении реальной сложности.

M2: src/callback.rs — strict legacy action codec; src/keyboard.rs — native markup builders, layout and validation; existing request/message/edit modules handle transport and callback answers. No separate Telegram client or DTO layer. Button style remains an SDK gap.

M2 keyboard layout groups distinguish explicit rows from consecutive weighted additions; default row widths use exact integer ratios. Request constructors assign final validation; setters only change the typed SDK payload. Special payment/game buttons are rejected on current ordinary message operations; dedicated endpoint handling is deferred to M6.

M3: src/handler.rs — typed registry and explicit event handlers; inbound.rs — authenticated bounded route and strict decoder, narrow SDK business ID compatibility; polling.rs — native lifecycle and one-batch polling, caller-owned offset/deadline. No new transport, global worker, durable replay state or schema changes.

M3 review: polling rejects known malformed batches and contains SDK unwinds at the request-future boundary. Registry acknowledges only valid unknown SDK Error envelopes, with UnknownEvent fallback. Inbound sender_chat() preserves anonymous chat identity; typed private Business wire decoder detects duplicate fields before native conversion. No separate transport or global panic hook.

M4: src/bot.rs — bot commands/info and menu/profile reads; src/chat_management.rs — chat settings, reactions, forum topics and invite links; src/members.rs — membership and permissions. Existing request.rs owns setters, native SDK types and sanitized errors. No custom transport or duplicated Telegram DTOs. deleteChatPhoto return mismatch and direct-message admin flag remain SDK gaps.

M4 review: verified two-request demotion; delete_photo recovers only a strict successful boolean result from native SDK; shared timestamp conversion, explicit edit expiry zero.

M5: files.rs wraps SDK GetFile and reuses the SDK HTTP client for strictly validated complete downloads with byte and time limits and delegates complete file writes to Laravel storage::Disk. storage.rs scopes typed expiring state over a caller-selected cache::Repository, not a durable storage contract. models.rs uses explicit pair-scoped chat registration and same-identity credential rotation; PostgreSQL advisory transaction lock serializes package bot registrations without changing schema. Direct SQL writers must preserve the identity invariant.

M5 review: Laravel returning write APIs map updated models directly; explicit Telegram identity and queue credential resolution use the writer. Default SDK client retains native timeouts and rejects redirects with automatic Referer disabled; externally supplied Bot remains a trusted transport. No alternate HTTP implementation or schema changes.

M6 supported subset: poll.rs owns scoped poll construction and native option validation; inline.rs validates native heterogeneous result envelopes; payment.rs constructs game/payment/business-aware requests and validates combinations. request.rs reuses typed PendingRequest and final validation hooks. keyboard.rs distinguishes ordinary markup from endpoint-specific first Pay/CallbackGame buttons. No new SDK DTO hierarchy, transport, payment persistence or fulfillment. Rich messages and newer SDK fields remain blocked.

M6 review: inline.rs inspects native InputMessageContent for every result variant; payment.rs owns shared invoice validation including inline invoices. Special markup derives from the actual message content. Poll payload validation lives in poll.rs; request.rs retains setters and typed validation hooks. Personalized result caching remains application-owned.

M7: commands.rs registers native Laravel commands only through provider opt-in. provider.rs validates trusted endpoint and configures the SDK client via a trusted builder callback; client.rs reapplies safe redirect/Referer/timeout policy. models.rs resolves fresh credentials and builds clients from config. notification.rs makes explicit routes notifiables and messages native notifications; no new durable job, credential serialization, retry engine or fake transport. scripts/test-local.py owns isolated PostgreSQL and Redis processes; native fakes and Wiremock remain test-only. Existing consumer crate contains a runnable example.

M7 review: retry policy explicitly disabled after HTTP builder customization; safe CLI confirmation and failed-job assertions, executable consumer CLI smoke. M8 release boundary approved: Laravel adapter over teloxide-core, native SDK access for unwrapped operations, no synthetic protocol support. See public capability/security documents.
