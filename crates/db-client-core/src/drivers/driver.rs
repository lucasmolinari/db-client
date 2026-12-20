use crate::{ConnectionPassword, ConnectionRecord, TableData, drivers::metadata::CatalogNode};

use std::future::Future;

pub trait Driver: Sized + Send + Sync {
    type Error: std::error::Error + Send + Sync + 'static;

    fn connect(
        connection: &ConnectionRecord,
        password: ConnectionPassword,
    ) -> impl Future<Output = Result<Self, Self::Error>> + Send;

    fn ping(&self) -> impl Future<Output = Result<(), Self::Error>> + Send;

    fn list_catalog(&self) -> impl Future<Output = Result<Vec<CatalogNode>, Self::Error>> + Send;

    fn fetch_table(
        &self,
        schema: &str,
        table: &str,
    ) -> impl Future<Output = Result<TableData, Self::Error>> + Send;
}

pub async fn test_driver_connection<D: Driver>(
    connection: &ConnectionRecord,
    password: ConnectionPassword,
) -> Result<(), D::Error> {
    let driver = D::connect(connection, password).await?;
    driver.ping().await
}
