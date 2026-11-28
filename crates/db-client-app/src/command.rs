use std::sync::mpsc::{Receiver, Sender, channel};

use crate::domain::{AppModal, ConnectionForm, Message, Task};

pub(crate) enum Command {
    OpenModal(AppModal),
    CloseModal,
    DismissError,
    RefreshConnections,
    SaveConnection(ConnectionForm),
    UpdateConnection(ConnectionForm),
    DeleteConnection(i64),
    ViewConnection(i64),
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
