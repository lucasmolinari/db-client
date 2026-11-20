# Use app, core, store, and driver crates

Status: accepted

DB Client uses a Cargo workspace with `db-client-app`, `db-client-core`, `db-client-store`, and `db-client-drivers`. App owns egui rendering and user interaction; core is the headless product workflow and owns shared state transitions, connection lifecycle, session ownership, and DBMS ports; store owns local application persistence, credentials, configuration, and storage-specific migrations; the driver crate owns DBMS drivers, SQL, and engine-specific data handling. App depends on core, store, and drivers; store and drivers depend on core; neither core, store, nor the driver crate depends on egui. A single package and a crate for every feature or UI concern were rejected as too weak and too fragmented, respectively.
