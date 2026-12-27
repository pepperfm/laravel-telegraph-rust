# Installation and development

[Back to README](../README.md) · [Next: Usage](usage.md)

## Dependency setup

For Laravel Rust 0.7, install Telegraph 1.3.0 from crates.io.

~~~sh
cargo add laravel-telegraph@1.3.0
~~~

For a Laravel application use the same compatible Laravel Rust version and PostgreSQL support. The tested dependency set at this checkpoint is:

| Component | Version |
|---|---|
| Rust / Cargo | 1.100.1, aarch64-apple-darwin |
| Declared MSRV | 1.99 (not independently tested with that exact toolchain) |
| laravel-rust / laravel-rust-queue | 0.7.0 / 0.7.0 |
| teloxide-core | 0.13.0 with rustls |
| SDK HTTP client | reqwest 0.12.28 |
| Laravel HTTP stack | reqwest 0.13.5 |

The crate declares Laravel and Queue 0.7, teloxide-core 0.13 and reqwest 0.12 version ranges. The tested lockfile resolves the above versions; consumers resolve their own dependency graph. This is not a promise that every future patch combination is compatible. Keep Laravel and Queue on the same tested patch, and verify a single instance of each package in the consumer graph. For Laravel Rust 0.3.x pin `laravel-telegraph = "=1.2.0"`. For Laravel Rust 0.2.x pin `laravel-telegraph = "=1.1.0"`. For Laravel Rust 0.1.x pin `laravel-telegraph = "=1.0.1"`; a caret requirement on 1.0.1 can select the incompatible newer release. do not mix framework lines in one consumer. Check with `cargo tree -d` and `cargo tree -i laravel-rust`. The repository gate checks resolved framework package identities using Cargo metadata. Two reqwest versions are intentional: their client types are not interchangeable. The adapter's HTTP builder accepts the SDK's 0.12 type.

## Standalone or Laravel application

Standalone clients need no database. For Laravel, register TelegraphServiceProvider. Enable commands via with_commands() and the route via with_registry() or with_webhook(). Configure per-bot webhook secrets through trusted configuration. Use the actual database bot row ID.

For a new PostgreSQL installation, explicitly enable TelegraphConfig::install_migrations before running the native migration command. The package does not create database tables implicitly. For existing bot/chat tables leave migrations disabled, review the [upgrade guide](upgrade.md), and back up your data.

Use the native database or Redis notification queue. Enable Laravel Rust's redis feature in your application for Redis; this package enables it only for its own tests. Configure and run the application's normal Laravel worker. No custom worker process is required.

## Runnable example

The repository contains an independent consumer crate, including a runnable telegraph-example binary and its [setup instructions](https://github.com/pepperfm/laravel-telegraph-rust/tree/master/tests/fixtures/consumer). It is intentionally excluded from the published archive. Its CLI is built and tested against disposable services with fixture configuration. It does not call real Telegram during the test gate.

## Local verification

From a repository checkout with PostgreSQL tools (initdb, pg_ctl, createdb), redis-server, Python 3 and Cargo installed:

~~~sh
cargo fmt --all -- --check
cargo check --locked --all-targets
cargo clippy --locked --all-targets -- -D warnings
python3 scripts/test-local.py
cargo clippy --locked --all-targets -- -W clippy::unwrap_used -W clippy::expect_used -W clippy::panic
cargo build --locked
cargo doc --locked --no-deps
~~~

The runner checks the dependency graph before starting services, uses disposable PostgreSQL databases, an isolated Redis process and Wiremock, runs doctests, checks the existing consumer API against Laravel Rust 0.7.0 and starts the example CLI. Never run ignored integration tests against application data. In an unpacked registry archive use cargo test --locked for the non-ignored test suite; the repository-only consumer fixture is absent.

## Release preparation

Review the changelog and scope, inspect cargo package --locked --list and verify the archive with cargo package --locked on the clean, reviewed release source. Version/tag/publish are deliberate maintainer actions, not part of local verification. A successful package build is not proof of registry publication.

## See Also

- [Usage](usage.md)
- [Capability scope](capabilities.md)
- [Upgrade](upgrade.md)
