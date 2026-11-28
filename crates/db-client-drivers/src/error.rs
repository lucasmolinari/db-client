#[derive(Debug, thiserror::Error)]
pub enum DriverError {
    #[error("{0}")]
    Postgres(#[from] tokio_postgres::Error),
    #[error("connection timed out")]
    Timeout,
}
