# Connections

A connection combines a saved DBMS configuration with its application context. The first usable milestone supports creating, editing, deleting, testing, and opening saved connections.

The connection form selects the connection type. The type selects the driver used to test and open the connection. PostgreSQL is the only selectable type in the first milestone.

The connection form assigns a connection color. The color button opens a picker with ten preset swatches, a saturation/brightness square, a hue slider, a `#RRGGBB` hex input, and a Confirm button. New connections use Mosaic Blue by default. The sidebar and connection tab use the stored color to identify the connection.

The password field masks input and offers an eye button that reveals the typed password while the button stays toggled on.

The application persists non-secret connection fields in its local SQLite database, storing colors as uppercase `#RRGGBB`. It stores passwords through the operating system credential service. Linux is the first supported platform, but connection and credential boundaries must remain portable to macOS and Windows.

Only one connection tab may be open for a saved connection. An unexpected database disconnect preserves the connection's item state, displays the disconnected state, and requires an explicit reconnect.

## PostgreSQL

The first milestone supports host, port, database, user, and password over plain TCP. TLS, SSH tunnels, and provider-specific integrations are outside that milestone.

A connection may own several physical sessions. In particular, every query editor owns a dedicated session so that its transactions, temporary tables, and session settings cannot leak into another editor or table browsing.

## Planned code

- `crates/db-client-app/src/connections/`
- `crates/db-client-app/src/persistence/`
- `crates/db-client-core/src/connections/`
- `crates/db-client-drivers/src/postgresql/`
