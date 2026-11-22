#[derive(Default, Debug)]
pub struct ConnectionRecord {
    pub id: i64,
    pub name: String,
    pub color: String,
    pub host: String,
    pub port: u16,
    pub database: String,
    pub username: String,
}

#[derive(Default)]
pub struct ConnectionList {
    connections: Vec<ConnectionRecord>,
}

impl ConnectionList {
    pub fn new(connections: Vec<ConnectionRecord>) -> Self {
        Self { connections }
    }

    pub fn all(&self) -> &[ConnectionRecord] {
        &self.connections
    }

    pub fn get(&self, id: i64) -> Option<&ConnectionRecord> {
        self.connections.iter().find(|c| c.id == id)
    }

    pub fn loaded(&mut self, connections: Vec<ConnectionRecord>) {
        self.connections = connections;
    }
}

pub trait ConnectionRepository {
    type Error;

    fn list(&self) -> Result<Vec<ConnectionRecord>, Self::Error>;

    fn insert(
        &mut self,
        connection: ConnectionRecord,
        password: Option<&str>,
    ) -> Result<i64, Self::Error>;

    fn update(
        &mut self,
        connection: ConnectionRecord,
        password: Option<&str>,
    ) -> Result<i64, Self::Error>;

    fn delete(&mut self, id: i64) -> Result<(), Self::Error>;

    fn get(&self, id: i64) -> Result<ConnectionRecord, Self::Error>;
}
