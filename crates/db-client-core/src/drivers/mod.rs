use crate::connections::{ConnectionPassword, ConnectionRecord};

use std::future::Future;

pub trait Driver {
    type Error;
    fn test(
        connection: &ConnectionRecord,
        password: ConnectionPassword,
    ) -> impl Future<Output = Result<(), Self::Error>> + Send;
}
