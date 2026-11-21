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
            connections,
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
            Command::OpenModal(app_modal) => self.state.modal = Some(app_modal),
            Command::CloseModal => self.state.modal = None,
            Command::DismissError => self.state.error = None,
            Command::RefreshConnections => self.refresh_connections()?,
            Command::SaveConnection(connection_form) => {
                self.save_connection(connection_form)?;
                self.state.modal = None;
            }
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

    fn refresh_connections(&mut self) -> Result<(), StoreError> {
        self.state.connections = self.config_repository.list()?;
        Ok(())
    }

    fn save_connection(&mut self, form: state::ConnectionForm) -> Result<(), StoreError> {
        let connection = Connection {
            id: 0,
            name: form.name,
            color: form.color,
            host: form.host,
            port: 5432, // TODO: parse properly
            database: form.database,
            username: form.username,
        };
        self.config_repository.insert(connection, &form.password)?;
        self.refresh_connections()
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        crate::ui::show(ui, &mut self.state, &self.commands);

        egui::CentralPanel::default().show(ui, |ui| ui.heading("workspace"));
        self.drain_commands(ui.ctx());
    }
}

use crate::{
    command::{Command, Commands},
    state::{self, State},
};

use db_client_core::connections::{Connection, ConnectionRepository};
use db_client_store::{SQLiteConnectionRepository, StoreError};

use eframe::egui;
use std::sync::mpsc::Receiver;
