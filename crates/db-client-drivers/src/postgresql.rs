use std::time::Duration;

use crate::{CONNECT_TIMEOUT, DEFAULT_QUERY_LIMIT, error::DriverError};
use db_client_core::{
    CatalogNode, ConnectionPassword, ConnectionRecord, Driver, TableData, TableInfo,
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

        let mut columns = vec![];
        let mut rows = vec![];
        // TODO: refactor to eventually get the data types
        for message in self.client.simple_query(&query).await? {
            match message {
                SimpleQueryMessage::RowDescription(description) => {
                    columns = description
                        .iter()
                        .map(|column| column.name().to_string())
                        .collect();
                }
                SimpleQueryMessage::Row(row) => rows.push(
                    (0..row.len())
                        .map(|index| row.get(index).map(str::to_string))
                        .collect(),
                ),
                SimpleQueryMessage::CommandComplete(_) => {}
                _ => unreachable!(),
            }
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
