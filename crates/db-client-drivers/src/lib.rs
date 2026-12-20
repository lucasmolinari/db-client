pub mod error;
pub mod open_connection;
pub mod postgresql;

pub use error::DriverError;
pub use open_connection::OpenConnection;
pub use postgresql::PostgresDriver;

use std::time::Duration;

pub(crate) const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
pub(crate) const DEFAULT_QUERY_LIMIT: u16 = 250;
