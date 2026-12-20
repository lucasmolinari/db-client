use db_client_core::ConnectionList;

use crate::domain::{AppModal, Loading, Message, workspace::Workspace};

pub(crate) struct State {
    pub(crate) workspace: Workspace,
    pub(crate) sidebar_expanded: bool,
    pub(crate) connections: ConnectionList,

    pub(crate) modal: Option<AppModal>,
    pub(crate) error: Option<String>,    // used in error modal
    pub(crate) message: Option<Message>, // used as feedback to user actions
    pub(crate) loading: Loading,         // used to track loading state of async tasks
}

impl Default for State {
    fn default() -> Self {
        Self {
            workspace: Workspace::default(),
            sidebar_expanded: true,
            connections: ConnectionList::default(),
            modal: None,
            error: None,
            message: None,
            loading: Loading::default(),
        }
    }
}
