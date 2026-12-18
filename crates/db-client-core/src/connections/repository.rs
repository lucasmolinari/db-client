use crate::{ConnectionPassword, ConnectionRecord};

pub trait ConnectionRepository {
    type Error;

    fn list(&self) -> Result<Vec<ConnectionRecord>, Self::Error>;

    fn insert(
        &mut self,
        connection: ConnectionRecord,
        password: ConnectionPassword,
    ) -> Result<i64, Self::Error>;

    fn update(
        &mut self,
        connection: ConnectionRecord,
        password: ConnectionPassword,
    ) -> Result<i64, Self::Error>;

    fn delete(&mut self, id: i64) -> Result<(), Self::Error>;

    fn get(&self, id: i64) -> Result<ConnectionRecord, Self::Error>;

    fn get_password(&self, id: i64) -> Result<ConnectionPassword, Self::Error>;
}
