# db-client-store

Local application persistence and credential storage.

## Owns

- SQLite schema and migrations for non-secret application data.
- Saved connection records and restored workspace state.
- The persisted connection type of each saved connection.
- Operating-system credential storage for passwords.
- Storage-specific errors and configuration loading.

## Dependencies

This crate may depend on `db-client-core`, `rusqlite`, `keyring`, `serde`, and `thiserror`. It must not depend on `db-client-app`, `eframe`, `egui`, or DBMS driver crates.
