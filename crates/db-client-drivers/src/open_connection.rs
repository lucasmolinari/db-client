use std::sync::Arc;

use db_client_core::{CatalogNode, Driver};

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
}
