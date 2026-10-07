# Row Viewer

The row viewer replaces the datagrid inside the same table item. Esc or the back action returns to the table's prior datagrid state.

Its navigation has two views:

- Data provides a column filter followed by one editable field per column. Primary-key and foreign-key fields carry the same badges as the datagrid.
- Info lists every column's DBMS type and key role. A PostgreSQL foreign key shows its target as `schema.table(column)`.

The row viewer participates in the table item's pending row changes rather than opening a separate item tab.

## Planned code

- `crates/db-client-app/src/features/postgresql/table/row_viewer/`
