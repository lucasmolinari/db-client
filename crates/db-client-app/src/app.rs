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

            Command::Connect(id) => self.do_connect(ctx, id)?,
            Command::Connected(id, result) => {
                match result {
                    Ok(c) => {
                        self.state.open_connections.insert(id, c);
                        self.do_fetch_catalog(ctx, id)?;
                    }
                    Err(err) => self.state.error = Some(err),
                }
                ctx.request_repaint();
            }
            Command::Disconnect(id) => {
                self.state.open_connections.remove(&id);
                self.state.catalogs.remove(&id);
            }
            Command::TestConnection(connection_form) => {
                self.state.message = None;
                self.do_test_connection(ctx, connection_form)?;
            }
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

            Command::CatalogLoaded(id, result) => match result {
                Ok(catalog) => {
                    self.state.catalogs.insert(id, catalog);
                    ctx.request_repaint();
                }
                Err(err) => self.state.error = Some(err),
            },

            Command::TaskFinished(task) => self.state.loading.finish(task),
        }
        Ok(())
    }

    fn spawn<F>(&mut self, ctx: &egui::Context, task: Task, future: F)
    where
        F: std::future::Future<Output = Command> + Send + 'static,
    {
        self.state.loading.start(task);
        let commands = self.commands.clone();
        let ctx = ctx.clone();

        self.runtime.spawn(async move {
            let command = future.await;
            commands.send(command);
            commands.send(Command::TaskFinished(task));
            ctx.request_repaint();
        });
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

    fn do_connect(&mut self, ctx: &egui::Context, id: i64) -> anyhow::Result<()> {
        if self.state.loading.is(Task::Connect(id)) {
            return Ok(());
        }
        if self.state.open_connections.contains_key(&id) {
            self.state.open_connections.remove(&id);
        }

        let connection = match self.state.connections.get(id).cloned() {
            Some(c) => c,
            None => self.config_repository.get(id)?,
        };
        let password = self.config_repository.get_password(id)?;

        self.spawn(ctx, Task::Connect(id), async move {
            let result = match connection.connection_type {
                ConnectionType::PSQL => PostgresDriver::connect(&connection, password)
                    .await
                    .map(|d| OpenConnection::Postgres(Arc::new(d)))
                    .map_err(|e| e.to_string()),
                ConnectionType::Unknown => Err("Uknown connection type".to_string()),
            };
            Command::Connected(id, result)
        });

        Ok(())
    }

    fn do_fetch_catalog(&mut self, ctx: &egui::Context, id: i64) -> anyhow::Result<()> {
        if self.state.loading.is(Task::LoadCatalog(id)) {
            return Ok(());
        }

        let Some(connection) = self.state.open_connections.get(&id).cloned() else {
            self.state.error = Some("Connection is not open".to_string());
            return Ok(());
        };

        self.state.catalogs.remove(&id);

        self.spawn(ctx, Task::LoadCatalog(id), async move {
            let result = connection.list_catalog().await.map_err(|e| e.to_string());
            Command::CatalogLoaded(id, result)
        });

        Ok(())
    }

    fn do_test_connection(
        &mut self,
        ctx: &egui::Context,
        form: ConnectionForm,
    ) -> anyhow::Result<()> {
        let form = form.clone();
        let (connection, password) = form.to_connection();

        self.spawn(ctx, Task::TestConnection, async move {
            let result = match connection.connection_type {
                ConnectionType::PSQL => {
                    test_driver_connection::<PostgresDriver>(&connection, password)
                        .await
                        .map_err(|err| err.to_string())
                }
                ConnectionType::Unknown => Err("Unknown connection type".to_string()),
            };
            Command::TestedConnection(result)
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
    domain::{ConnectionForm, Message, State, Task},
};

use db_client_core::{
    ConnectionList, ConnectionRepository, ConnectionType, Driver, test_driver_connection,
};
use db_client_drivers::{OpenConnection, PostgresDriver};
use db_client_store::SQLiteConnectionRepository;

use eframe::egui;
use std::sync::{Arc, mpsc::Receiver};
