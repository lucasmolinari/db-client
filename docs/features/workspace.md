# Workspace

The application uses one native window. It starts with a connection chooser and never opens a connection automatically.

The left sidebar contains a local search field and a DBMS-specific catalog tree. The workspace occupies the right side.

## Tabs

The workspace has two tab rows:

1. Connection tabs contain one tab per open connection. Opening the same saved connection again focuses its existing tab.
2. Item tabs contain the selected connection's open items. Selecting another connection swaps the entire item-tab row.

Connection overview, schema information, and table items are unique within a connection: opening one again focuses its existing item tab. Query editors are independent items, so a connection may have several.

Closing a connection tab asks for confirmation, then closes the tab and disconnects the connection.

Each connection retains its open item tabs when closed. Reopening it restores those tabs and each query editor's SQL text. Datagrid pages, selections, search input, query results, and execution state are transient.

## Visual reference

See [product visual language](../../brand/docs/05-product-visual-language.md) and [applications](../../brand/docs/07-applications.md) for visual direction. The project owner reviews every egui rendering and interaction before it is complete.

## Planned code

- `crates/db-client-app/src/workspace/`
- `crates/db-client-app/src/connections/`
- `crates/db-client-core/src/workspace/`
