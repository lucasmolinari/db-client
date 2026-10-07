# db-client-app

The native frontend and executable.

## Owns

- egui and eframe rendering.
- User input and interaction state.
- The shared workspace, connection chooser, theme, and widgets.
- DBMS-specific feature views.
- Local UI persistence and development-only mock mode.

## Dependencies

This crate may depend on `db-client-core`, `db-client-drivers`, and approved UI or persistence libraries. It must not depend directly on external DBMS driver libraries or expose driver types to feature views.
