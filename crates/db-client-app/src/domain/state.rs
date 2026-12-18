use std::collections::HashMap;

use db_client_core::{CatalogNode, ConnectionList};
use db_client_drivers::OpenConnection;

use crate::domain::{AppModal, Loading, Message};

pub(crate) struct State {
    pub(crate) sidebar_expanded: bool,
    pub(crate) connections: ConnectionList,
    pub(crate) open_connections: HashMap<i64, OpenConnection>,
    pub(crate) catalogs: HashMap<i64, Vec<CatalogNode>>, // list of schemas, tables, etc... of each connection
    pub(crate) modal: Option<AppModal>,
    pub(crate) error: Option<String>,    // used in error modal
    pub(crate) message: Option<Message>, // used as feedback to user actions
    pub(crate) loading: Loading,         // used to track loading state of async tasks
}

impl Default for State {
    fn default() -> Self {
        Self {
            sidebar_expanded: true,
            connections: ConnectionList::default(),
            open_connections: HashMap::default(),
            catalogs: HashMap::default(),
            modal: None,
            error: None,
            message: None,
            loading: Loading::default(),
        }
    }
}
