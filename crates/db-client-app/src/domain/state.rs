use std::collections::HashMap;

use db_client_core::{CatalogNode, ConnectionList, TableData};
use db_client_drivers::ConnectedDriver;

use crate::domain::{AppModal, Loading, Message};

pub(crate) struct State {
    pub(crate) sidebar_expanded: bool,
    pub(crate) connections: ConnectionList,
    pub(crate) connected_drivers: HashMap<i64, ConnectedDriver>,
    pub(crate) catalogs: HashMap<i64, Vec<CatalogNode>>, // list of schemas, tables, etc... of each connection
    // TODO: define a proper data structure for this. we should allow more than one table data loaded in memory
    pub(crate) table_data: Option<TableData>,
    pub(crate) selected_row: Option<usize>,
    pub(crate) selected_cell: Option<(usize, usize)>, // x, y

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
            connected_drivers: HashMap::default(),
            catalogs: HashMap::default(),
            table_data: None,
            selected_row: None,
            selected_cell: None,
            modal: None,
            error: None,
            message: None,
            loading: Loading::default(),
        }
    }
}
