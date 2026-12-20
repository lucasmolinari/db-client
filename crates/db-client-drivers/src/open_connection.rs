use std::sync::Arc;

use db_client_core::{CatalogNode, Driver, TableData};

use crate::{DriverError, PostgresDriver};

#[derive(Debug, Clone)]
pub enum OpenConnection {
    Postgres(Arc<PostgresDriver>),
}

impl OpenConnection {
    pub async fn list_catalog(&self) -> Result<Vec<CatalogNode>, DriverError> {
        match self {
            OpenConnection::Postgres(driver) => driver.list_catalog().await,
        }
    }

    pub async fn fetch_table(&self, schema: &str, table: &str) -> Result<TableData, DriverError> {
        match self {
            OpenConnection::Postgres(driver) => driver.fetch_table(schema, table).await,
        }
    }
}
