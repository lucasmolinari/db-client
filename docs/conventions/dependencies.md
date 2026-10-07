# Dependencies

Add or change a dependency only with project-owner approval. Use the smallest feature set needed by the current implementation step.

## Approved foundation set

| Crate | Dependency | Features and purpose |
|---|---|---|
| `db-client-app` | `eframe 0.36` | Defaults plus `persistence`; use the `eframe::egui` re-export. |
| `db-client-app` | `serde 1` | `derive` for versioned persisted application state. |
| `db-client-app` | `keyring 4` | Default `v1` stores: Secret Service on Linux, Keychain on macOS, and Credential Manager on Windows. |
| `db-client-app` | `thiserror 2` | Typed frontend, persistence, and credential errors. |
| `db-client-core` | `serde 1` | `derive` for shared state that app persistence owns. |
| `db-client-core` | `thiserror 2` | Typed workflow and port errors. |
| `db-client-drivers` | `tokio 1` | `rt-multi-thread`, `net`, `sync`, and `time`; one driver-owned runtime with two worker threads. |
| `db-client-drivers` | `tokio-postgres 0.7` | PostgreSQL physical sessions and query cancellation. |
| `db-client-drivers` | `deadpool-postgres 0.14` | Small PostgreSQL browsing pool. |
| `db-client-drivers` | `thiserror 2` | Typed driver and DBMS-operation errors. |

Eframe persistence stores one versioned application-state value through native `Storage`. Query editors use direct `tokio-postgres` sessions; only independent browsing operations use `deadpool-postgres`. Bounded Tokio channels stay behind a synchronous DBMS handle, so app and core do not expose Tokio channel types.

## Deferred

Do not add these until an approved feature requires them:

- TLS implementations.
- Direct `egui` dependency.
- SQLx or an ORM.
- `serde_json`, `chrono`, `uuid`, or JSON database-value support.
- Generic channel crates.
- MySQL or SQLite drivers.
- Datagrid or SQL-editor helper crates.
