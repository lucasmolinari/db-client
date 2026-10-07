# db-client-drivers

DBMS drivers for the ports defined by `db-client-core`.

## Owns

- Physical database sessions.
- Driver configuration and protocol use.
- DBMS-specific SQL, catalog access, and value decoding.
- PostgreSQL first, with MySQL and SQLite drivers added later.

## Dependencies

This crate depends on `db-client-core` and may use approved DBMS driver libraries. PostgreSQL uses `tokio-postgres` for physical sessions and `deadpool-postgres` for browsing operations. It must not depend on `db-client-app`, egui, or UI types.
