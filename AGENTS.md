# laravel-telegraph — Laravel Rust

Общение и пояснения агенту на русском. Публичный README и документация API на английском.

- Перед задачей читать .ai-factory/DESCRIPTION.md, ARCHITECTURE.md, RULES.md, rules/base.md и актуальный локальный план.
- Workflow: aif-plan, aif-implement, aif-review, aif-fix, aif-verify. Не отмечать задачу завершённой без проверок. Ветки, коммиты и push только по согласованию.
- Для Laravel Rust использовать writing-laravel-rust-apps, если доступен, и локальные docs установленной версии. Не угадывать API по PHP или Axum.
- SP является источником требований к адаптеру, а не шаблоном архитектуры. Не менять SP, SP-Rust, рабочую схему или данные. Миграции пакета только для явно выбранной новой установки.
- Не выводить секреты. Тесты с изолированной конфигурацией.

## Локальные Rust quality gates

- Для aif-implement/aif-fix форматировать только изменённые Rust-файлы (rustfmt с настройками проекта), затем из корня выполнить:
  - `cargo fmt --all -- --check`
  - `cargo check --locked --all-targets`
  - `cargo clippy --locked --all-targets -- -D warnings`
  - `python3 scripts/test-local.py`
- Для aif-review проверять результаты и diff, включая staged/unstaged/untracked файлы; для aif-verify повторить полный набор и `cargo build --locked`. Перед коммитом проверить локальный gate.
- Дополнительный локальный проход для review/verify: `cargo clippy --locked --all-targets -- -W clippy::unwrap_used -W clippy::expect_used -W clippy::panic`. Конфигурация Clippy разрешает эти три конструкции в тестах. Новые предупреждения вне тестов блокируют завершение; существующие оценивать по diff относительно базового HEAD. После устранения всех исходных предупреждений перевести три линта в deny в Cargo.toml.
- Cargo.toml запрещает unsafe, игнорирование must_use, todo!, unimplemented!, dbg! и удержание синхронного lock guard через await. Не ослаблять lint levels, не добавлять allow/expect или исключения ради зелёной проверки. Не изменять тесты, чтобы скрыть дефект.
- В прикладном коде использовать Result/Option, ? и явные типизированные ошибки; не скрывать ошибки через .ok(), let _ или бессмысленные defaults. Исключения для инвариантов и fail-closed тестовой инфраструктуры требуют узкого обоснования. Не клонировать данные только для обхода borrow checker без оценки ownership; не использовать блокирующий I/O в async, бесконтрольные задачи, глобальное изменяемое состояние.
- Не запускать интеграционные тесты на рабочей БД. scripts/test-local.py поднимает временные PostgreSQL и Redis, запускает обычные тесты, fresh/legacy/CLI и Redis worker сценарии на отдельных базах, затем останавливает только созданные процессы. Не запускать рабочий worker/scheduler или обращаться к реальному Telegram для локальных проверок.
- Фиксировать реальные результаты каждой проверки, включая пропущенные/заблокированные. Новое нарушение блокирует завершение; существующие проблемы отдельно сообщать. Линтер не разрешает менять поведение или storage contracts.
- Всё выполняется локально. Не добавлять CI/CD, git hooks, внешние действия и зависимости ради этих проверок. Cargo audit не является обязательным gate, пока инструмент отдельно не согласован.

Ясные имена, короткие функции, Rustfmt, типизированные ошибки и Result/Option. Комментарии только для неочевидного намерения. Не добавлять шумное логирование.

## Карта проекта

- src/lib.rs — публичный API; src/client.rs, message.rs, error.rs — транспорт.
- src/provider.rs, models.rs, inbound.rs, webhook.rs, notification.rs — интеграция Laravel Rust.
- database/migrations/ — opt-in migrations; tests/ — проверки; scripts/test-local.py — изолированный runner. Внешний consumer: tests/fixtures/consumer/ (compile compatibility 0.1.0); docs/compatibility.md — инвентаризация upstream и evidence.
- README.md — публичная документация; .ai-factory/config.yaml — настройки AI Factory; DESCRIPTION.md и ARCHITECTURE.md — контекст.
- .ai-factory/plans/, PLAN.md и FIX_PLAN.md — локальные планы, не коммитить.

- src/request.rs — typed SDK request wrapper; src/operations.rs — message operations; src/attachments.rs — media; src/edit.rs — edits; src/attachment_limits.rs — checked local file policy (imagesize); tests/m1.rs — wire contracts.

- src/callback.rs — legacy callback codec; src/keyboard.rs — native keyboard builders and markup validation; tests/keyboards.rs and tests/keyboard_transport.rs — layout and HTTP contracts.
- src/handler.rs — registry; src/inbound.rs — authenticated bounded decoding; src/polling.rs — native webhook lifecycle and polling. tests/inbound.rs, tests/laravel.rs, tests/polling.rs cover contracts.
- src/bot.rs, src/chat_management.rs, src/members.rs — M4 management; tests/management.rs checks native wire contracts and known SDK gap.

- src/commands.rs — опциональные нативные CLI-команды; tests/commands.rs — изолированный CLI/HTTP gate. tests/notifications.rs — нативный notification fake; tests/sp_compat.rs — два реальных worker-драйвера; tests/fixtures/consumer/src/bin/telegraph-example.rs — runnable example.

- Граница релиза согласована 2026-12-03: Telegraph — Laravel-адаптер над teloxide-core. Не реализовывать функции Bot API, отсутствующие в SDK; документировать ограничения и предоставлять нативный sdk() для доступных методов без fluent-обёртки. Публичный контракт: docs/capabilities.md, docs/security.md, docs/installation.md и docs/upgrade.md.
