# Security and operational boundaries

[Previous: Capabilities](capabilities.md) · [Back to README](../README.md) · [Next: Upgrade](upgrade.md)

## Credentials and transport

Stored bot metadata omits the token from model Debug and serialization. Tokens are read separately from the writer at the point of use; queued payloads contain identifiers and text, not credentials. The existing PostgreSQL token column is not encrypted by the package. Protect database access, backups, environment variables, query observers and application logs. Do not put credentials in message content, state keys, webhook URLs or custom HTTP headers.

The adapter-built SDK client disables automatic HTTP retries, redirects and Referer headers, and applies a 17-second total timeout. These policies are applied after trusted builder customization. Use try_new for recoverable initialization failures. from_bot and sdk() expose the native transport and types: caller-supplied clients must enforce equivalent policies; raw SDK errors and debug representations may contain credentials. Custom API URLs must be trusted HTTP(S) endpoints, with HTTPS over untrusted networks. Only configure trusted proxies and TLS settings; do not enable wire tracing, supply untrusted proxy/endpoint data or weaken certificate validation.

The package cannot guarantee exactly-once delivery. A transport/invalid-response error means the delivery outcome is unknown. Explicit Telegram rejection, rate limiting and migration are separately represented. Queued Telegram failures are terminal; decide whether to retry at the application level. A process crash, upstream proxy or queue redelivery can still duplicate an operation.

## Inbound updates

The provider route checks the configured per-bot secret before reading a bounded body (2 MiB), decoding or querying for the bot. Distinct secrets, duplicate header rejection, constant-time comparison for equal-length bytes, malformed known envelope rejection and unknown event handling are tested. Use HTTPS and a strong independently generated secret for every bot. The route identifier is a database row ID, not a credential.

The webhook secret authenticates the delivery channel, not the user's authorization to perform an action. Check the user and sender-chat identity, validate callback data against your domain and enforce update idempotency as needed. Authenticated delivery may be replayed. A native event may carry untrusted text, entity offsets or file metadata; application code must validate inputs before using SDK helper methods that assume valid Telegram data. The raw decode_update helper does not authenticate.

## Files and state

The checked download path validates relative segments, status 200, absence of Content-Range, streamed byte limits, known metadata size and a total Telegram deadline. It downloads completely before handing bytes to a Laravel disk. The SDK metadata response itself does not have the same byte cap; use a trusted endpoint. Disk backend, write atomicity and permissions belong to Laravel and the application; S3 was not verified. Caller-supplied paths and file inputs must be authorized. Checked local uploads are not a security sandbox for hostile files or concurrent local filesystem changes.

Scoped state is built on Laravel cache; its lifetime and durability depend on the selected backend. Do not store credentials in state. Applications choose keys, value types, access controls and expiration.

## Payments and operations

Invoices and pre-checkout/shipping answers have typed checks, but the application must authenticate the customer, match the order and charge, enforce idempotency and fulfill or refund intentionally. The library does not automatically accept payments, retry or issue refunds. Real payments were not used in testing.

The console commands are opt-in. Bot credentials are entered through a masked prompt; webhook registration/removal require confirmation or explicit --force. The registration prompt includes the bot row and target origin, not the full path. The status command omits the raw URL and error details.

## Verification scope

Local tests cover webhook authentication/malformed payloads, callback encoding, credential rotation and sanitized errors, bounded files, native notifications, isolated Database and Redis workers, and rejection of retries after custom HTTP configuration. A live Telegram smoke test, external security certification, advisory database scan, production DB migration and complete current Bot API parity are not claimed. Keep dependencies reviewed as part of application maintenance.

## See Also

- [Capability scope](capabilities.md)
- [Usage](usage.md)
- [Compatibility evidence](compatibility.md)
