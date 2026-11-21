use db_client_core::connections::Connection;

pub struct State {
    pub sidebar_expanded: bool,
    pub connections: Vec<Connection>,
    pub modal: Option<AppModal>,
    pub error: Option<String>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            sidebar_expanded: true,
            connections: vec![],
            modal: None,
            error: None,
        }
    }
}

pub enum AppModal {
    NewConnection(ConnectionForm),
}

pub enum Command {
    OpenModal(AppModal),
    CloseModal,
}

#[derive(Debug)]
pub struct ConnectionForm {
    pub name: String,
    pub color: String,
    pub host: String,
    pub port: String,
    pub database: String,
    pub username: String,
    pub password: String,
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
