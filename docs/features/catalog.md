# Catalog

The sidebar exposes the selected DBMS's native catalog hierarchy. The shared shell does not force PostgreSQL, MySQL, and SQLite into one hierarchy or one set of feature views.

Selecting a connection opens its overview. Selecting a catalog namespace opens its information item. Selecting a table opens its table item. Opening the same browsed item again focuses its existing item tab.

## PostgreSQL

Opening a connection loads the names of every visible schema and table so sidebar search can cover the complete connection. Detailed metadata loads when its item opens. The sidebar shows system schemas as well as user schemas and shows tables only, not views or other relation kinds.

The connection overview shows the connection name, PostgreSQL version, host, port, database, user, connection status, and schemas.

Schema information shows the schema name, owner, table count, estimated total rows, and its tables. Total rows come from PostgreSQL planner statistics rather than `COUNT(*)` scans.

## Planned code

- `crates/db-client-app/src/features/postgresql/catalog/`
- `crates/db-client-app/src/features/postgresql/overview/`
- `crates/db-client-drivers/src/postgresql/catalog/`
