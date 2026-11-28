use crate::connections::ConnectionRecord;

use std::future::Future;

pub trait Driver {
    type Error;
    fn test(
        connection: &ConnectionRecord,
        password: Option<String>,
    ) -> impl Future<Output = Result<(), Self::Error>> + Send;
}
