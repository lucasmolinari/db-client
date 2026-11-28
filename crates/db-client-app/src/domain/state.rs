use db_client_core::connections::ConnectionList;

use crate::domain::{AppModal, Message};

pub(crate) struct State {
    pub(crate) sidebar_expanded: bool,
    pub(crate) connections: ConnectionList,
    pub(crate) modal: Option<AppModal>,
    pub(crate) error: Option<String>,    // used in error modal
    pub(crate) message: Option<Message>, // used as feedback to user actions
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
