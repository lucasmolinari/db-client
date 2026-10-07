# Implement PostgreSQL first

Status: accepted

DB Client implements PostgreSQL first, with MySQL and SQLite planned later. The application shares its shell, theme, widgets, and workspace mechanics, while each DBMS owns feature behavior that depends on its catalog hierarchy or SQL semantics. A PostgreSQL-only product and one normalized feature UI for every DBMS were rejected.
