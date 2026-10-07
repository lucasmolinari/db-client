# Datagrid

The datagrid is the reusable tabular display used by table items and query results. It owns cell, header, selection, focus, primary-key, and foreign-key presentation. Features around the datagrid own querying and navigation.

## Table browsing

A table page contains 100 rows. The database query has no default `ORDER BY`; row order is therefore unspecified until explicit sorting behavior is designed.

Pagination provides First, Previous, a page-number input, Next, and Last. Normal browsing uses an estimated matching-row count. Last runs an exact count with the active Search predicate before navigating to the true final page.

Search accepts a DBMS-specific SQL predicate, not free text. For PostgreSQL, `id = 3` produces a table query whose `WHERE` expression is `id = 3`, together with the active pagination. Enter or the Apply button runs Search and returns to page one. PostgreSQL syntax errors are shown as database errors.

Primary-key and foreign-key columns use distinct styles and badges. Activating a foreign-key value shows its referenced record below the datagrid.

With a row selected, Tab opens the row viewer, Delete marks the row for deletion, and Ctrl+D duplicates it. Marked and duplicated rows are visually distinct, and the table toolbar shows the number of pending changes.

## Query results

Each row-producing statement uses the same datagrid. A statement result contains at most 1,000 rows and states when more rows were truncated.

## Planned code

- `crates/db-client-app/src/widgets/datagrid/`
- `crates/db-client-app/src/features/postgresql/table/`
- `crates/db-client-drivers/src/postgresql/table/`
