# Use tokio-postgres and deadpool-postgres

Status: accepted

The PostgreSQL implementation uses `tokio-postgres` for physical sessions and `deadpool-postgres` for a small browsing pool. Query editors use dedicated `tokio-postgres` sessions rather than pooled connections so transaction and session state remain stable; `CancelToken` provides server-side query cancellation. SQLx, synchronous `postgres`, and a custom pool were rejected because the DBMS boundary permits engine-specific drivers and PostgreSQL session behavior matters more than one driver API across DBMSs.

`db-client-drivers` owns one Tokio multi-thread runtime with two worker threads for all DBMS drivers. The frontend and core remain independent of runtime management.
