#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("unsupported database schema version: {0}")]
    UnsupportedSchemaVersion(i64),
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}
