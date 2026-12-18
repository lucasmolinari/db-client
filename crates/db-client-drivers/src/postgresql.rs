use std::time::Duration;

use crate::{CONNECT_TIMEOUT, error::DriverError};
use db_client_core::{CatalogNode, ConnectionPassword, ConnectionRecord, Driver, TableInfo};
use tokio_postgres::{Config, NoTls};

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
        let schemas = self.schemas().await?;
        let mut nodes = Vec::with_capacity(schemas.len());
        // TODO: load all tables in one catalog query instead of one per schema
        for name in schemas {
            let tables = self.tables(&name).await?;
            nodes.push(CatalogNode::Branch {
                name,
                children: tables.into_iter().map(CatalogNode::Table).collect(),
            })
        }
        Ok(nodes)
    }
}

impl PostgresDriver {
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
