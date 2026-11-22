#[derive(Default, Debug)]
pub struct Connection {
    pub id: i64,
    pub name: String,
    pub color: String, // hex
    pub host: String,
    pub port: String,
    pub database: String,
    pub username: String,
}

pub trait ConnectionRepository {
    type Error;

    fn list(&self) -> Result<Vec<Connection>, Self::Error>;

    fn insert(
        &mut self,
        connection: Connection,
        password: Option<&str>,
    ) -> Result<i64, Self::Error>;

    fn update(
        &mut self,
        connection: Connection,
        password: Option<&str>,
    ) -> Result<i64, Self::Error>;

    fn delete(&mut self, id: i64) -> Result<(), Self::Error>;
}
