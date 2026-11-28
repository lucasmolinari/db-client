use db_client_core::connections::{ConnectionPassword, ConnectionRecord, ConnectionType};

#[derive(Debug, Clone)]
pub(crate) struct ConnectionForm {
    pub(crate) id: Option<i64>, // filled if editing
    pub(crate) name: String,
    pub(crate) color: String,
    pub(crate) host: String,
    pub(crate) port: String,
    pub(crate) database: String,
    pub(crate) username: String,
    pub(crate) password: String,
    pub(crate) connection_type: ConnectionType,
}

impl Default for ConnectionForm {
    fn default() -> Self {
        Self {
            id: None,
            host: "localhost".into(),
            name: String::new(),
            color: String::new(),
            port: "5432".into(),
            database: String::new(),
            username: String::new(),
            password: String::new(),
            connection_type: ConnectionType::PSQL,
        }
    }
}

impl From<&ConnectionRecord> for ConnectionForm {
    fn from(connection: &ConnectionRecord) -> Self {
        Self {
            id: Some(connection.id),
            name: connection.name.clone(),
            color: connection.color.clone(),
            host: connection.host.clone(),
            port: connection.port.to_string(),
            database: connection.database.clone(),
            username: connection.username.clone(),
            password: String::new(),
            connection_type: connection.connection_type.clone(),
        }
    }
}

impl ConnectionForm {
    pub(crate) fn validate(&self) -> Result<(), &'static str> {
        if self.name.trim().is_empty() {
            return Err("Name is required");
        }
        if self.host.trim().is_empty() {
            return Err("Host is required");
        }
        if self.database.trim().is_empty() {
            return Err("Database is required");
        }
        if self.username.trim().is_empty() {
            return Err("Username is required");
        }
        if self.port.trim().parse::<u16>().is_err() {
            return Err("Port should be numeric");
        }
        Ok(())
    }

    pub(crate) fn to_connection(&self) -> (ConnectionRecord, ConnectionPassword) {
        let connection = ConnectionRecord {
            id: self.id.unwrap_or(0),
            name: self.name.trim().into(),
            color: self.color.trim().into(),
            host: self.host.trim().into(),
            port: self.port.trim().parse::<u16>().unwrap_or_default(),
            database: self.database.trim().into(),
            username: self.username.trim().into(),
            connection_type: self.connection_type.clone(),
        };

        let password = ConnectionPassword::new(self.password.clone());

        (connection, password)
    }
}
