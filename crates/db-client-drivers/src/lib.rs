pub mod connected_driver;
pub mod error;
pub mod postgresql;

pub use connected_driver::ConnectedDriver;
pub use error::DriverError;
pub use postgresql::PostgresDriver;

use std::time::Duration;

pub(crate) const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
pub(crate) const DEFAULT_QUERY_LIMIT: u16 = 250;
