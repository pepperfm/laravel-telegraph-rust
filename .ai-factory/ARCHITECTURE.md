# Архитектура laravel-telegraph

## Выбранный подход

Компактная модульная библиотека с разделением технических обязанностей (упрощённая layered architecture). Проект уже имеет плоскую структуру Rust-модулей и не содержит самостоятельного бизнес-домена. Сохраняем существующую организацию; DDD, микросервисы, дополнительные абстрактные репозитории и самостоятельные адаптеры транспорта не нужны.

## Структура

| Модуль | Ответственность |
|---|---|
| src/lib.rs | Публичный API и re-export типов |
| src/client.rs | Telegraph, Chat, MenuRequest; вызовы SDK |
| src/message.rs | Fluent builder MessageRequest и отправка |
| src/error.rs | Безопасные типизированные ошибки SDK |
| src/webhook.rs | Разбор команд, валидация и сравнение секретов |
| src/inbound.rs | HTTP webhook, декодирование и вызов обработчика |
| src/provider.rs | Service Provider, typed config, регистрация маршрута и миграций |
| src/models.rs | Laravel ORM, метаданные бота, получение credentials и chat client |
| src/notification.rs | Нативная доставка Notifications и терминальные ошибки |
| database/migrations/ | Опциональная схема для новой установки |
| tests/ | Unit/HTTP и PostgreSQL fixtures |
| scripts/test-local.py | Полностью локальный тестовый runner |

## Направление зависимостей

Приложение → публичные типы библиотеки → transport SDK / Laravel Rust. client/message используют teloxide-core и Error; transport не обращается к ORM и контейнеру. models создают transport client, notification использует models и client. inbound связывает модели, проверку секретов и обработчик приложения, зарегистрированный provider. Никакой продуктовой логики или зависимостей на SP в библиотеке.

## Потоки

Исходящая доставка: StoredChat по row_id либо DirectChat по bot_id и Telegram chat_id → разрешение credentials из базы → Telegraph/Chat → SDK → результат или Error. Нативный queued delivery сохраняет исходную типизацию в DeliveryFailure и помечает ошибки отправки терминальными; не гарантирует exactly-once. Не добавлять автоматические повторы без явного согласования.

Входящий webhook: per-bot secret → проверка envelope → типизированный Update → загрузка бота → обработчик приложения. Повреждённые известные обновления получают 400, корректные неизвестные типы 204. Авторизация и replay/idempotency принадлежат приложению.

## Persistence и безопасность

telegraph_bots и telegraph_chats совместимы со схемой SP; токен отсутствует в публичной модели. Миграции по умолчанию выключены. Новые поля/таблицы и изменения внешних контрактов требуют согласования. Не выводить сырой ответ SDK или секреты. Сохранять отдельные понятия database ID и Telegram ID.

## Тестирование

Unit-тесты для команд и классификации; Wiremock для HTTP-контрактов; отдельные свежая и legacy PostgreSQL базы, штатный database queue worker. Проверки из AGENTS.md обязательны. Не считать fixture доказательством end-to-end parity SP. Расширять структуру только при появлении реальной сложности.
