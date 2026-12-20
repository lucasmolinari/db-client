use db_client_core::{ConnectionList, TableData};

use crate::domain::{AppModal, Loading, Message, workspace::Workspace};

pub(crate) struct State {
    pub(crate) workspace: Workspace,
    pub(crate) sidebar_expanded: bool,
    pub(crate) connections: ConnectionList,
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
            workspace: Workspace::default(),
            sidebar_expanded: true,
            connections: ConnectionList::default(),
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
