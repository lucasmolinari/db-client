use db_client_core::connections::{ConnectionList, ConnectionRecord};
use eframe::egui;

#[derive(Clone, Debug)]
pub(crate) enum MessageLevel {
    Success,
    Warning,
    Error,
}

#[derive(Clone, Debug)]
pub(crate) struct Message {
    pub(crate) text: String,
    level: MessageLevel,
}

impl Message {
    pub(crate) fn success(text: String) -> Self {
        Self {
            text,
            level: MessageLevel::Success,
        }
    }
    pub(crate) fn warning(text: String) -> Self {
        Self {
            text,
            level: MessageLevel::Warning,
        }
    }
    pub(crate) fn error(text: String) -> Self {
        Self {
            text,
            level: MessageLevel::Error,
        }
    }

    pub(crate) fn color(&self) -> egui::Color32 {
        match self.level {
            MessageLevel::Success => egui::Color32::LIGHT_GREEN,
            MessageLevel::Warning => egui::Color32::YELLOW,
            MessageLevel::Error => egui::Color32::LIGHT_RED,
        }
    }
}

pub(crate) struct State {
    pub(crate) sidebar_expanded: bool,
    pub(crate) connections: ConnectionList,
    pub(crate) modal: Option<AppModal>,
    pub(crate) error: Option<String>,
    pub(crate) message: Option<Message>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            sidebar_expanded: true,
            connections: ConnectionList::default(),
            modal: None,
            error: None,
            message: None,
        }
    }
}

pub(crate) enum AppModal {
    Connection(ConnectionForm),
}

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
}

impl Default for ConnectionForm {
    fn default() -> Self {
        Self {
            id: None,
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

    pub(crate) fn to_connection(&self) -> (ConnectionRecord, Option<&str>) {
        let connection = ConnectionRecord {
            id: self.id.unwrap_or(0),
            name: self.name.trim().into(),
            color: self.color.trim().into(),
            host: self.host.trim().into(),
            port: self.port.trim().parse::<u16>().unwrap_or_default(),
            database: self.database.trim().into(),
            username: self.username.trim().into(),
        };

        let password = (!self.password.is_empty()).then_some(self.password.as_str());

        (connection, password)
    }
}
