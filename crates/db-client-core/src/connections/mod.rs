mod password;

pub use password::ConnectionPassword;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum ConnectionType {
    #[default]
    PSQL,
    Unknown,
}
impl std::fmt::Display for ConnectionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConnectionType::PSQL => write!(f, "PostgreSQL"),
            ConnectionType::Unknown => write!(f, "Unknown"),
        }
    }
}
impl std::str::FromStr for ConnectionType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "PostgreSQL" => Ok(ConnectionType::PSQL),
            "Unknown" => Ok(ConnectionType::Unknown),
            _ => Err(format!("Unknown connection type: {}", s)),
        }
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
pub struct ConnectionRecord {
    pub id: i64,
    pub name: String,
    pub color: String,
    pub host: String,
    pub port: u16,
    pub database: String,
    pub username: String,
    pub connection_type: ConnectionType,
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
        password: ConnectionPassword,
    ) -> Result<i64, Self::Error>;

    fn update(
        &mut self,
        connection: ConnectionRecord,
        password: ConnectionPassword,
    ) -> Result<i64, Self::Error>;

    fn delete(&mut self, id: i64) -> Result<(), Self::Error>;

    fn get(&self, id: i64) -> Result<ConnectionRecord, Self::Error>;
}
