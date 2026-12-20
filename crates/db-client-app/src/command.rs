use std::sync::mpsc::{Receiver, Sender, channel};

use db_client_core::{CatalogNode, ConnectionRecord, TableData, TableInfo};
use db_client_drivers::ConnectedDriver;

use crate::domain::{AppModal, ConnectionForm, Message, Task};

pub(crate) enum Command {
    OpenModal(AppModal),
    CloseModal,
    DismissError,
    RefreshConnections,
    ConnectionsLoaded(Result<Vec<ConnectionRecord>, String>),
    SaveConnection(ConnectionForm),
    UpdateConnection(ConnectionForm),
    DeleteConnection(i64),
    ViewConnection(i64),
    Connect(i64),
    Disconnect(i64),
    Connected(i64, Result<(ConnectedDriver, Vec<CatalogNode>), String>),
    LoadTable(i64, TableInfo),
    LoadedTable(i64, TableInfo, Result<TableData, String>),
    TestConnection(ConnectionForm),
    TestedConnection(Result<(), String>),
    SetMessage(Option<Message>),
    TaskFinished(Task),
}

#[derive(Clone)]
pub(crate) struct Commands(Sender<Command>);

impl Commands {
    pub(crate) fn channel() -> (Self, Receiver<Command>) {
        let (sender, receiver) = channel();
        (Self(sender), receiver)
    }

    pub(crate) fn send(&self, command: Command) {
        let _ = self.0.send(command);
    }
}
