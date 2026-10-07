# Query Editor

A connection may own several query editors. Each query editor has a dedicated physical session, preserving its transaction, temporary-table, and session-setting state without exposing that state to other editors or browsing operations.

The application restores query editor tabs and their SQL text when the connection reopens. It does not restore result data or execution state. Persisted SQL is ordinary local app data and is not encrypted.

Run executes the selected SQL when text is selected; otherwise it executes the full editor. Ctrl+Enter follows the same rule. A batch with several statements produces one result or command status per statement.

The query editor accepts any SQL supported by the active DBMS, including data-changing and schema-changing statements, without classifying statements or adding destructive-query confirmations.

Execution runs outside the UI thread and can be cancelled. Each row-producing statement returns at most 1,000 rows and clearly marks truncation. Results use the shared datagrid.

## Planned code

- `crates/db-client-app/src/features/postgresql/query_editor/`
- `crates/db-client-core/src/query/`
- `crates/db-client-drivers/src/postgresql/query/`
