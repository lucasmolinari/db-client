# Name the connection type ConnectionType

Status: accepted

A saved connection carries a connection type that selects the driver and the DBMS-specific behavior used for that connection. The type is named `ConnectionType` in code and `connection_type` in storage, while DBMS keeps its product meaning as the database management system family itself.

`DBMS` as the type name was rejected because it conflated the product concept with one field on a connection record, and because the enum value that names a database product is not the product concept. Naming the enum `DBMS` also made `ConnectionRecord` read as a connection to a DBMS rather than a connection of a given type. The type lives in `db-client-core` because both the app and the store depend on core, and the driver crate depends on core, so core can select a driver without a dependency cycle.
