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

    fn render_sidebar(&mut self, ui: &mut egui::Ui) {
        let mut sidebar_expanded = self.state.sidebar_expanded;

        egui::Panel::left("sidebar")
            .resizable(true)
            .max_size(400.0)
            .show_collapsible(ui, &mut sidebar_expanded, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("Connections");

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("+").on_hover_text("New connection").clicked() {
                            self.commands
                                .send(Command::OpenModal(AppModal::NewConnection(
                                    state::ConnectionForm::default(),
                                )));
                        }

                        if ui
                            .button("⟳")
                            .on_hover_text("Refresh connections")
                            .clicked()
                        {
                            self.commands.send(Command::RefreshConnections);
                        }
                    });
                });

                ui.separator();

                for conn in &self.state.connections {
                    let color = Color32::from_hex(&conn.color).unwrap_or(Color32::GRAY);
                    ui.add_sized(
                        [ui.available_width(), 32.0],
                        Button::new(&conn.name).fill(color.gamma_multiply(0.2)),
                    );
                }

                ui.take_available_space();
            });

        self.state.sidebar_expanded = sidebar_expanded;
    }

    fn render_connection_dialog(&mut self, ctx: &egui::Context) {
        let Some(AppModal::NewConnection(form)) = &mut self.state.modal else {
            return;
        };

        let response = Modal::new(Id::new("new_connection")).show(ctx, |ui| {
            ui.heading("New connection");

            ui.horizontal(|ui| {
                ui.label("Name");
                ui.text_edit_singleline(&mut form.name);
                ui.label("Database");
                ui.text_edit_singleline(&mut form.database);
            });

            ui.horizontal(|ui| {
                ui.label("Host");
                ui.text_edit_singleline(&mut form.host);
                ui.label("Port");
                ui.text_edit_singleline(&mut form.port);
            });

            ui.horizontal(|ui| {
                ui.label("username");
                ui.text_edit_singleline(&mut form.username);
                ui.label("password");
                ui.add(TextEdit::singleline(&mut form.password).password(true));
            });

            if ui.button("Save").clicked() {
                self.commands.send(Command::SaveConnection(form.clone()))
            }
        });

        if response.should_close() {
            self.commands.send(Command::CloseModal);
        }
    }

    fn render_error_modal(&mut self, ctx: &egui::Context) {
        let Some(error) = &self.state.error else {
            return;
        };

        let response = Modal::new(egui::Id::new("error_modal")).show(ctx, |ui| {
            ui.set_width(320.0);
            ui.heading("Error");
            ui.add_space(8.0);
            ui.label(error);
            ui.add_space(8.0);
            if ui.button("Close").clicked() {
                self.commands.send(Command::DismissError)
            }
        });

        if response.should_close() {
            self.commands.send(Command::DismissError)
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.render_sidebar(ui);
        self.render_connection_dialog(ui.ctx());
        self.render_error_modal(ui.ctx());

        egui::CentralPanel::default().show(ui, |ui| ui.heading("workspace"));
        self.drain_commands(ui.ctx());
    }
}

use crate::command::{Command, Commands};
use crate::state;
use crate::state::{AppModal, State};
use db_client_core::connections::{Connection, ConnectionRepository};
use db_client_store::{SQLiteConnectionRepository, StoreError};

use eframe::egui;
use egui::{Button, Color32, Id, Modal, TextEdit};
use std::sync::mpsc::Receiver;
