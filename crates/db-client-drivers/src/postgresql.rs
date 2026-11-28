use std::time::Duration;

use crate::error::DriverError;
use db_client_core::connections::{ConnectionPassword, ConnectionRecord};
use db_client_core::drivers::Driver;
use tokio_postgres::{Config, NoTls};

pub struct PostgresDriver {}

impl Driver for PostgresDriver {
    type Error = DriverError;

    async fn test(
        connection: &ConnectionRecord,
        password: ConnectionPassword,
    ) -> Result<(), Self::Error> {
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

        tokio::time::timeout(Duration::from_secs(10), async {
            let (client, conn) = config.connect(NoTls).await?;
            let task = tokio::spawn(conn);
            client.simple_query("SELECT 1").await?;
            task.abort();
            Ok::<(), DriverError>(())
        })
        .await
        .map_err(|_| DriverError::Timeout)?
    }
}
