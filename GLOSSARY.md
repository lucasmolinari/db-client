# Mosaic Glossary

Canonical language for product behavior, documentation, code, and conversation.

## Product

**Mosaic**:
The native desktop database client.
_Avoid_: DB Client, Latte
_Docs_: [README.md](README.md)

**DBMS**:
A supported database management system family, such as PostgreSQL, MySQL, or SQLite.
_Avoid_: Backend or provider when referring to a database system
_Docs_: [Decision 0002](docs/decisions/0002-postgresql-first.md)

**Connection**:
A saved DBMS configuration and its application context. When open, it owns one connection tab and may use multiple physical sessions.
_Avoid_: Using connection to mean exactly one physical database session
    _Docs_: [Connections](docs/features/connections.md)

**Connection type**:
The DBMS family a connection targets, such as PostgreSQL. It selects the driver and the DBMS-specific behavior used for that connection.
_Avoid_: DBMS when referring to the type value of a connection
    _Docs_: [Decision 0006](docs/decisions/0006-connection-type.md)

**Connection color**:
The RGB color assigned to a saved connection to identify it in the sidebar and connection tab.
_Avoid_: Label color
    _Docs_: [Connections](docs/features/connections.md)

**Session**:
A physical DBMS session with its own transaction and session state. Each query editor owns a dedicated session.
_Avoid_: Connection
_Docs_: [Query editor](docs/features/query-editor.md)

## Workspace

**Workspace**:
The right-hand application area containing connection tabs, item tabs, and the selected item. Always say _Cargo workspace_ when referring to Rust packages.
_Avoid_: Content area, main panel
_Docs_: [Workspace](docs/features/workspace.md)

**Connection tab**:
A top-row tab representing one open connection and selecting that connection's items.
_Docs_: [Workspace](docs/features/workspace.md)

**Item**:
A connection-owned workspace view: connection overview, schema information, table view, row viewer, or query editor.
_Docs_: [Workspace](docs/features/workspace.md)

**Item tab**:
A second-row tab representing one open item within the selected connection.
_Docs_: [Workspace](docs/features/workspace.md)

## Data

**Datagrid**:
The reusable grid that displays tabular values in table views and query results.
_Avoid_: Table when referring to the UI component
_Docs_: [Datagrid](docs/features/datagrid.md)

**Search**:
The table-view input whose value is a DBMS-specific SQL predicate applied to the table query.
_Avoid_: Row filter, data filter
_Docs_: [Datagrid](docs/features/datagrid.md)

**Row viewer**:
The table-item mode that replaces the datagrid to show one selected row's data and column information.
_Docs_: [Row viewer](docs/features/row-viewer.md)

**Query editor**:
An item for writing and running DBMS-specific SQL through its own session.
_Docs_: [Query editor](docs/features/query-editor.md)
