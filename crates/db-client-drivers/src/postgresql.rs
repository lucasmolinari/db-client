use std::time::Duration;

use crate::{CONNECT_TIMEOUT, DEFAULT_QUERY_LIMIT, error::DriverError};
use db_client_core::{
    CatalogNode, Cell, ConnectionPassword, ConnectionRecord, Driver, ForeignKey, TableColumn,
    TableData, TableInfo, TableRow,
};
use tokio_postgres::{Config, NoTls, SimpleQueryMessage};

pub struct PostgresDriver {
    client: tokio_postgres::Client,
    task: tokio::task::JoinHandle<Result<(), tokio_postgres::Error>>,
}

impl Driver for PostgresDriver {
    type Error = DriverError;

    async fn connect(
        connection: &ConnectionRecord,
        password: ConnectionPassword,
    ) -> Result<Self, Self::Error> {
        let mut config = Config::new();
        config
            .host(&connection.host)
            .port(connection.port)
            .dbname(&connection.database)
            .user(&connection.username)
            .connect_timeout(Duration::from_secs(5));
        if let Some(pswd) = password.as_option() {
            config.password(pswd);
        }

        let (client, conn) = tokio::time::timeout(CONNECT_TIMEOUT, { config.connect(NoTls) })
            .await
            .map_err(|_| DriverError::Timeout)??;
        let task = tokio::spawn(conn);

        Ok(Self { client, task })
    }

    async fn ping(&self) -> Result<(), Self::Error> {
        self.client.simple_query("SELECT 1").await?;
        Ok(())
    }

    async fn list_catalog(&self) -> Result<Vec<CatalogNode>, Self::Error> {
        let query = "
            SELECT n.nspname, c.relname, c.relkind::text
            FROM pg_catalog.pg_namespace n
            LEFT JOIN pg_catalog.pg_class c
              ON c.relnamespace = n.oid
             AND c.relkind IN ('r', 'p', 'v', 'm', 'f')
            WHERE n.nspname NOT IN ('pg_toast')
              AND n.nspname NOT LIKE 'pg_temp_%'
              AND n.nspname NOT LIKE 'pg_toast_temp_%'
            ORDER BY n.nspname, c.relname
        ";
        let rows = self.client.query(query, &[]).await?;

        let mut nodes: Vec<CatalogNode> = Vec::new();
        for row in rows {
            let schema: String = row.get(0);
            let new_schema = match nodes.last() {
                Some(CatalogNode::Branch { name, .. }) => name != &schema,
                _ => true,
            };
            if new_schema {
                nodes.push(CatalogNode::Branch {
                    name: schema.clone(),
                    children: Vec::new(),
                });
            }
            if let (Some(name), Some(kind)) = (
                row.get::<_, Option<String>>(1),
                row.get::<_, Option<String>>(2),
            ) {
                let table = TableInfo {
                    schema,
                    name,
                    kind: if matches!(kind.as_str(), "r" | "p") {
                        db_client_core::TableKind::Table
                    } else {
                        db_client_core::TableKind::Other
                    },
                };
                if let Some(CatalogNode::Branch { children, .. }) = nodes.last_mut() {
                    children.push(CatalogNode::Table(table));
                }
            }
        }

        Ok(nodes)
    }

    async fn fetch_table(&self, schema: &str, table: &str) -> Result<TableData, Self::Error> {
        let query = format!(
            "SELECT * FROM {}.{} LIMIT {}",
            quote_ident(schema),
            quote_ident(table),
            DEFAULT_QUERY_LIMIT
        );

        let columns_query = "
            SELECT
                a.attname,
                format_type(a.atttypid, a.atttypmod),
                EXISTS (
                    SELECT 1
                    FROM pg_catalog.pg_constraint con
                    WHERE con.conrelid = c.oid
                      AND con.contype = 'p'
                      AND a.attnum = ANY (con.conkey)
                )
            FROM pg_catalog.pg_attribute a
            JOIN pg_catalog.pg_class c ON c.oid = a.attrelid
            JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace
            WHERE n.nspname = $1
              AND c.relname = $2
              AND a.attnum > 0
              AND NOT a.attisdropped
            ORDER BY a.attnum
        ";

        let mut columns: Vec<TableColumn> = self
            .client
            .query(columns_query, &[&schema, &table])
            .await?
            .into_iter()
            .map(|row| TableColumn {
                name: row.get(0),
                data_type: Some(row.get(1)),
                primary_key: row.get(2),
                foreign_keys: Vec::new(),
            })
            .collect();

        let foreign_keys_query = "
            SELECT
                src.attname,
                tn.nspname,
                tc.relname,
                tgt.attname
            FROM pg_catalog.pg_constraint con
            JOIN pg_catalog.pg_class c ON c.oid = con.conrelid
            JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace
            JOIN LATERAL unnest(con.conkey, con.confkey)
                WITH ORDINALITY AS pair(src_attnum, tgt_attnum, ord) ON true
            JOIN pg_catalog.pg_attribute src
                ON src.attrelid = con.conrelid AND src.attnum = pair.src_attnum
            JOIN pg_catalog.pg_class tc ON tc.oid = con.confrelid
            JOIN pg_catalog.pg_namespace tn ON tn.oid = tc.relnamespace
            JOIN pg_catalog.pg_attribute tgt
                ON tgt.attrelid = con.confrelid AND tgt.attnum = pair.tgt_attnum
            WHERE con.contype = 'f'
              AND n.nspname = $1
              AND c.relname = $2
            ORDER BY con.conname, pair.ord
        ";

        for row in self
            .client
            .query(foreign_keys_query, &[&schema, &table])
            .await?
        {
            let column_name: String = row.get(0);
            let foreign_key = ForeignKey {
                schema: Some(row.get(1)),
                table: row.get(2),
                column: row.get(3),
            };
            if let Some(column) = columns.iter_mut().find(|column| column.name == column_name) {
                column.foreign_keys.push(foreign_key);
            }
        }

        let mut rows = Vec::new();
        for message in self.client.simple_query(&query).await? {
            let SimpleQueryMessage::Row(row) = message else {
                continue;
            };
            let cells = (0..row.len())
                .map(|index| match row.get(index) {
                    Some(value) => Cell::Text(value.to_string()),
                    None => Cell::Null,
                })
                .collect();
            rows.push(TableRow { cells });
        }

        Ok(TableData { columns, rows })
    }
}

impl PostgresDriver {
    #[allow(dead_code)]
    async fn schemas(&self) -> Result<Vec<String>, DriverError> {
        let query = "
            SELECT nspname
            FROM pg_catalog.pg_namespace
            WHERE nspname NOT IN ('pg_toast')
              AND nspname NOT LIKE 'pg_temp_%'
              AND nspname NOT LIKE 'pg_toast_temp_%'
            ORDER BY nspname
        ";
        let schemas: Vec<String> = self
            .client
            .query(query, &[])
            .await?
            .into_iter()
            .map(|row| row.get::<_, String>(0))
            .collect();

        Ok(schemas)
    }

    #[allow(dead_code)]
    async fn tables(&self, schema: &str) -> Result<Vec<TableInfo>, DriverError> {
        let query = "
            SELECT c.relname, c.relkind::text
            FROM pg_catalog.pg_class c
            JOIN pg_catalog.pg_namespace n on n.oid = c.relnamespace
            WHERE n.nspname = $1
              AND c.relkind IN ('r', 'p', 'v', 'm', 'f')
            ORDER BY c.relname
        ";
        let tables: Vec<TableInfo> = self
            .client
            .query(query, &[&schema])
            .await?
            .into_iter()
            .map(|row| TableInfo {
                schema: schema.to_string(),
                name: row.get(0),
                kind: if matches!(row.get::<_, String>(1).as_str(), "r" | "p") {
                    db_client_core::TableKind::Table
                } else {
                    db_client_core::TableKind::Other
                },
            })
            .collect();

        Ok(tables)
    }
}

// turns a raw identifier into a sql identifier:
// users -> "users"
// weird"name -> "weird""name"
fn quote_ident(ident: &str) -> String {
    format!("\"{}\"", ident.replace('"', "\"\""))
}

impl Drop for PostgresDriver {
    fn drop(&mut self) {
        self.task.abort();
    }
}
impl std::fmt::Debug for PostgresDriver {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PostgresDriver")
            .field("closed", &self.client.is_closed())
            .field("task", &self.task)
            .finish_non_exhaustive()
    }
}
