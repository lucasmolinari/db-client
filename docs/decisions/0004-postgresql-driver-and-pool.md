# Use tokio-postgres without a connection pool

Status: accepted

The PostgreSQL implementation uses `tokio-postgres` directly, with one `PostgresDriver` value owning the live `Client` and spawned connection task. `CancelToken` provides server-side query cancellation.

`deadpool-postgres`, SQLx, and synchronous `postgres` were rejected: a desktop client opens one live connection per connected database rather than multiplexing many concurrent request handlers, so connection pooling adds indirection around session state and cancellation without benefit.

[0007](0007-app-owns-tokio-runtime.md) amends the runtime ownership in this record so `db-client-app` owns the Tokio runtime.
