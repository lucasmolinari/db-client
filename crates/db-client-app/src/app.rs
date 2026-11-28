pub(crate) struct App {
    config_repository: SQLiteConnectionRepository,
    state: State,
    commands: Commands,
    command_rx: Receiver<Command>,
    runtime: tokio::runtime::Runtime,
}

impl App {
    pub(crate) fn new() -> anyhow::Result<Self> {
        let config_repository = SQLiteConnectionRepository::open()?;
        let connections = config_repository.list()?;
        let state = State {
            connections: ConnectionList::new(connections),
            ..State::default()
        };

        let (commands, command_rx) = Commands::channel();
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()?;

        Ok(Self {
            state,
            config_repository,
            commands,
            command_rx,
            runtime,
        })
    }

    fn apply(&mut self, command: Command, ctx: &egui::Context) -> anyhow::Result<()> {
        match command {
            Command::OpenModal(app_modal) => {
                self.state.message = None;
                self.state.modal = Some(app_modal);
            }
            Command::CloseModal => {
                self.state.message = None;
                self.state.modal = None;
            }
            Command::DismissError => self.state.error = None,
            Command::SetMessage(message) => {
                self.state.message = message;
                ctx.request_repaint();
            }

            Command::RefreshConnections => self.do_refresh_connections()?,
            Command::SaveConnection(connection_form) => self.do_save_connection(connection_form)?,
            Command::UpdateConnection(connection_form) => {
                self.do_update_connection(connection_form)?
            }
            Command::DeleteConnection(id) => self.do_delete_connection(id)?,
            Command::ViewConnection(_id) => todo!("probably will be rendered in the workspace"),

            Command::TestConnection(connection_form) => self.do_test_connection(connection_form)?,
            Command::TestedConnection(result) => {
                match result {
                    Ok(_) => {
                        self.state.message =
                            Some(Message::success("Connection test succeeded".into()))
                    }
                    Err(err) => self.state.message = Some(Message::error(err)),
                }
                ctx.request_repaint();
            }
        }
        Ok(())
    }

    fn drain_commands(&mut self, ctx: &egui::Context) {
        while let Ok(command) = self.command_rx.try_recv() {
            if let Err(error) = self.apply(command, ctx) {
                self.state.error = Some(error.to_string());
            }
            ctx.request_repaint();
        }
    }

    fn do_refresh_connections(&mut self) -> anyhow::Result<()> {
        self.state
            .connections
            .loaded(self.config_repository.list()?);
        Ok(())
    }

    fn do_save_connection(&mut self, form: ConnectionForm) -> anyhow::Result<()> {
        if let Err(error) = form.validate() {
            self.state.message = Some(Message::error(error.into()));
            return Ok(());
        };

        let (connection, password) = form.to_connection();

        self.config_repository.insert(connection, password)?;
        self.state.message = None;
        self.state.modal = None;

        self.do_refresh_connections()
    }

    fn do_update_connection(&mut self, form: ConnectionForm) -> anyhow::Result<()> {
        if let Err(error) = form.validate() {
            self.state.message = Some(Message::error(error.into()));
            return Ok(());
        };

        let (connection, password) = form.to_connection();

        self.config_repository.update(connection, password)?;
        self.state.message = None;
        self.state.modal = None;

        self.do_refresh_connections()
    }

    fn do_delete_connection(&mut self, id: i64) -> anyhow::Result<()> {
        self.config_repository.delete(id)?;
        self.do_refresh_connections()
    }

    fn do_test_connection(&mut self, form: ConnectionForm) -> anyhow::Result<()> {
        let commands = self.commands.clone();
        self.runtime.spawn(async move {
            let (connection, password) = form.to_connection();
            match connection.connection_type {
                ConnectionType::PSQL => {
                    let result = db_client_drivers::PostgresDriver::test(&connection, password)
                        .await
                        .map_err(|err| err.to_string());
                    commands.send(Command::TestedConnection(result));
                }
                ConnectionType::Unknown => commands.send(Command::SetMessage(Some(
                    Message::error("Unknown connection type".into()),
                ))),
            }
        });
        Ok(())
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
    domain::{ConnectionForm, Message, State},
};

use db_client_core::connections::{ConnectionList, ConnectionRepository, ConnectionType};
use db_client_core::drivers::Driver;
use db_client_store::SQLiteConnectionRepository;

use eframe::egui;
use std::sync::mpsc::Receiver;
