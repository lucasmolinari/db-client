pub(crate) struct App {
    config_repository: SQLiteConnectionRepository,
    state: State,
    commands: Commands,
    command_rx: Receiver<Command>,
}

impl App {
    pub(crate) fn new() -> Result<Self, StoreError> {
        let config_repository = SQLiteConnectionRepository::open()?;
        let connections = config_repository.list()?;
        let state = State {
            connections: ConnectionList::new(connections),
            ..State::default()
        };

        let (commands, command_rx) = Commands::channel();

        Ok(Self {
            state,
            config_repository,
            commands,
            command_rx,
        })
    }

    fn apply(&mut self, command: Command) -> Result<(), StoreError> {
        match command {
            Command::OpenModal(app_modal) => {
                self.state.warning = None;
                self.state.modal = Some(app_modal);
            }
            Command::CloseModal => {
                self.state.warning = None;
                self.state.modal = None;
            }
            Command::DismissError => self.state.error = None,
            Command::RefreshConnections => self.do_refresh_connections()?,
            Command::SaveConnection(connection_form) => self.do_save_connection(connection_form)?,
            Command::UpdateConnection(connection_form) => {
                self.do_update_connection(connection_form)?
            }

            Command::DeleteConnection(id) => self.do_delete_connection(id)?,
            Command::ViewConnection(_id) => todo!("probably will be rendered in the workspace"),
        }
        Ok(())
    }

    fn drain_commands(&mut self, ctx: &egui::Context) {
        while let Ok(command) = self.command_rx.try_recv() {
            if let Err(error) = self.apply(command) {
                self.state.error = Some(error.to_string());
            }
            ctx.request_repaint();
        }
    }

    fn do_refresh_connections(&mut self) -> Result<(), StoreError> {
        self.state
            .connections
            .loaded(self.config_repository.list()?);
        Ok(())
    }

    fn do_save_connection(&mut self, form: state::ConnectionForm) -> Result<(), StoreError> {
        if let Err(error) = form.validate() {
            self.state.warning = Some(error.into());
            return Ok(());
        };

        let (connection, password) = form.to_connection();

        self.config_repository.insert(connection, password)?;
        self.state.warning = None;
        self.state.modal = None;

        self.do_refresh_connections()
    }

    fn do_update_connection(&mut self, form: state::ConnectionForm) -> Result<(), StoreError> {
        if let Err(error) = form.validate() {
            self.state.warning = Some(error.into());
            return Ok(());
        };

        let (connection, password) = form.to_connection();

        self.config_repository.update(connection, password)?;
        self.state.warning = None;
        self.state.modal = None;

        self.do_refresh_connections()
    }

    fn do_delete_connection(&mut self, id: i64) -> Result<(), StoreError> {
        self.config_repository.delete(id)?;
        self.do_refresh_connections()
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        crate::ui::show(ui, &mut self.state, &self.commands);
        self.drain_commands(ui.ctx());
    }
}

use crate::{
    command::{Command, Commands},
    state::{self, State},
};

use db_client_core::connections::{ConnectionList, ConnectionRepository};
use db_client_store::{SQLiteConnectionRepository, StoreError};

use eframe::egui;
use std::sync::mpsc::Receiver;
