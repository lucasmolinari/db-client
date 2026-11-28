# db-client-app

The native frontend and executable.

## Owns

- egui and eframe rendering.
- User input and interaction state.
- The shared workspace, connection chooser, theme, and widgets.
- The connection type selector in the connection form.
- DBMS-specific feature views.
- Calls `db-client-store` for local SQLite persistence and credentials.

## Dependencies

This crate may depend on `db-client-core`, `db-client-store`, `db-client-drivers`, `anyhow` for error handling, and approved UI libraries. It must not expose storage types to feature views or depend directly on external DBMS driver libraries.
