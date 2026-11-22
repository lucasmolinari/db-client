use db_client_core::connections::Connection;

pub(crate) struct State {
    pub(crate) sidebar_expanded: bool,
    pub(crate) connections: Vec<Connection>,
    pub(crate) modal: Option<AppModal>,
    pub(crate) error: Option<String>,
    pub(crate) warning: Option<String>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            sidebar_expanded: true,
            connections: vec![],
            modal: None,
            error: None,
            warning: None,
        }
    }
}

pub(crate) enum AppModal {
    NewConnection(ConnectionForm),
}

#[derive(Debug, Clone)]
pub(crate) struct ConnectionForm {
    pub(crate) name: String,
    pub(crate) color: String,
    pub(crate) host: String,
    pub(crate) port: String,
    pub(crate) database: String,
    pub(crate) username: String,
    pub(crate) password: String,
}

impl Default for ConnectionForm {
    fn default() -> Self {
        Self {
            host: "localhost".into(),
            name: String::new(),
            color: String::new(),
            port: String::new(),
            database: String::new(),
            username: String::new(),
            password: String::new(),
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
}
