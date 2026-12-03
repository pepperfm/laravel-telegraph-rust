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
