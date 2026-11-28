#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("record not found: {0}")]
    NotFound(i64),
    #[error("unsupported database schema version: {0}")]
    UnsupportedSchemaVersion(i64),
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    #[error("keyring error: {0}")]
    Keyring(#[from] keyring::Error),
}
