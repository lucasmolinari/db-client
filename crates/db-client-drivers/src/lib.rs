pub mod error;
pub mod postgresql;

pub use error::DriverError;
pub use postgresql::PostgresDriver;

use std::time::Duration;

pub(crate) const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
