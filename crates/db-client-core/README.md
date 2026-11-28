# db-client-core

The headless product workflow shared by every DBMS.

## Owns

- Shared identities and state transitions.
- Connection lifecycle and open-connection identity.
- Query-editor session ownership and operation lifecycle.
- The connection type that selects a driver.
- Ports implemented by DBMS integrations.

## Dependencies

This crate must remain independent of `db-client-app`, `db-client-drivers`, egui, and DBMS drivers. It may use approved general-purpose libraries that do not tie it to a frontend or DBMS.
