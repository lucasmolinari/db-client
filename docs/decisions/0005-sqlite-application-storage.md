# Use SQLite for local application storage

Status: accepted

DB Client stores non-secret application data in a local SQLite database owned by `db-client-store`. The database holds saved connection fields and restored workspace state; passwords remain in the operating system credential service. `rusqlite` with its bundled SQLite library is used for portable native storage. Eframe key-value persistence and a separate user-facing SQLite DBMS driver were rejected because application data needs explicit schema, transactions, and migrations without coupling local storage to a supported DBMS.
