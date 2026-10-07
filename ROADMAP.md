# Roadmap

This file tracks implementation status. Feature documents describe intended behavior regardless of status.

## Planning — complete

- Product language and documentation map.
- egui and eframe decision.
- PostgreSQL-first DBMS scope.
- App, core, and driver Cargo workspace boundaries.

## Foundation — in progress

- Complete: create the three-crate Cargo workspace without adding feature behavior.
- Complete: define crate responsibilities and dependency rules in each crate README.
- Complete: approve the minimal foundation dependency set.
- Next: centralize the `DB Client` display name.
- Establish the headless core command and state boundary.
- Establish the DBMS integration boundary with a PostgreSQL implementation slot and development-only mock mode.

## First usable milestone — planned

- Single-window shared workspace and connection chooser.
- Create, edit, delete, test, open, close, and manually reconnect saved PostgreSQL connections.
- Store passwords in the system credential service.
- PostgreSQL overview, schema information, catalog tree, and sidebar search.
- Read-only table datagrid with Search and pagination.
- Query editors with dedicated sessions, selection-or-editor execution, one result per statement, cancellation, and result limits.
- Restore item tabs and query-editor SQL when a connection reopens.
- Light and dark coffee-toned themes.

## Row inspection and editing — planned

- Row viewer Data and Info views.
- Primary-key and foreign-key presentation.
- Referenced-record preview.
- Pending edit, deletion, and duplication workflows.

## Additional DBMS support — planned

- MySQL feature implementation.
- SQLite feature implementation.

The shared shell, theme, widgets, and workspace mechanics remain common. Each DBMS owns feature behavior tied to its catalog hierarchy and SQL semantics.
