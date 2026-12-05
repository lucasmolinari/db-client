use std::time::Duration;

use crate::{CONNECT_TIMEOUT, error::DriverError};
use db_client_core::{ConnectionPassword, ConnectionRecord, Driver};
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
}

impl Drop for PostgresDriver {
    fn drop(&mut self) {
        self.task.abort();
    }
}
