use std::sync::Arc;

use crate::PostgresDriver;

#[derive(Debug)]
pub enum OpenConnection {
    Postgres(Arc<PostgresDriver>),
}
