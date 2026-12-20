# Dependencies

Add or change a dependency only with project-owner approval. Use the smallest feature set needed by the current implementation step.

## Approved foundation set

| Crate | Dependency | Features and purpose |
|---|---|---|
| `db-client-app` | `eframe 0.36` | Defaults; native application shell and rendering. |
| `db-client-app` | `egui-phosphor 0.14` | `subset` feature; `regular` icons for UI glyphs. |
| `db-client-core` | `serde 1` | `derive` for shared state and connection data. |
| `db-client-core` | `thiserror 2` | Typed workflow and port errors. |
| `db-client-store` | `rusqlite 0.43` | `bundled` for the local application database. |
| `db-client-store` | `keyring 4` | Default `v1` stores: Secret Service on Linux, Keychain on macOS, and Credential Manager on Windows. |
| `db-client-store` | `serde 1` | `derive` for stored application data. |
| `db-client-store` | `thiserror 2` | Typed storage and credential errors. |
| `db-client-drivers` | `tokio 1` | `rt-multi-thread`, `net`, `sync`, and `time`; one driver-owned runtime with two worker threads. |
| `db-client-drivers` | `tokio-postgres 0.7` | PostgreSQL physical sessions and query cancellation. |
| `db-client-drivers` | `deadpool-postgres 0.14` | Small PostgreSQL browsing pool. |
| `db-client-drivers` | `thiserror 2` | Typed driver and DBMS-operation errors. |

The local SQLite database stores non-secret application data, including saved connection fields and restored workspace state. `db-client-store` owns its schema and migrations. Passwords stay in the operating system credential service. Query editors use direct `tokio-postgres` sessions; only independent browsing operations use `deadpool-postgres`. Bounded Tokio channels stay behind a synchronous DBMS handle, so app and core do not expose Tokio channel types.

## Deferred

Do not add these until an approved feature requires them:

- TLS implementations.
- Direct `egui` dependency.
- SQLx or an ORM.
- `serde_json`, `chrono`, `uuid`, or JSON database-value support.
- Generic channel crates.
- MySQL or SQLite user-facing DBMS drivers.
- Datagrid or SQL-editor helper crates.
