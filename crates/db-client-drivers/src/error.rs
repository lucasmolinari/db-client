use std::error::Error;

#[derive(Debug, thiserror::Error)]
pub enum DriverError {
    #[error("{}", format_postgres_error(.0))]
    Postgres(#[from] tokio_postgres::Error),
    #[error("connection timed out")]
    Timeout,
}

fn format_postgres_error(err: &tokio_postgres::Error) -> String {
    if let Some(db_err) = err.as_db_error() {
        let mut msg = db_err.message().to_string();
        if let Some(detail) = db_err.detail().filter(|s| !s.is_empty()) {
            msg.push_str(&format!("\nDetail: {detail}"));
        }
        if let Some(hint) = db_err.hint().filter(|s| !s.is_empty()) {
            msg.push_str(&format!("\nHint: {hint}"));
        }
        return msg;
    }

    match err.source() {
        Some(source) => format!("{err}: {source}"),
        None => err.to_string(),
    }
}
