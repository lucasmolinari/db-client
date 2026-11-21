use crate::state;
use crate::state::{AppModal, State};
use eframe::egui;
use egui::{Button, Color32, Id, Modal, TextEdit};

use db_client_core::connections::{Connection, ConnectionRepository};
use db_client_store::{SQLiteConnectionRepository, StoreError};

pub(crate) struct App {
    config_repository: SQLiteConnectionRepository,
    state: State,
}

impl App {
    pub(crate) fn new() -> Result<Self, StoreError> {
        let config_repository = SQLiteConnectionRepository::open()?;
        let connections = config_repository.list()?;
        let state = State {
            connections,
            ..State::default()
        };

        Ok(Self {
            state,
            config_repository,
        })
    }

    fn refresh_connections(&mut self) -> Result<(), StoreError> {
        self.state.connections = self.config_repository.list()?;
        Ok(())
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
                            self.state.modal =
                                Some(AppModal::NewConnection(state::ConnectionForm::default()));
                        }

                        if ui
                            .button("⟳")
                            .on_hover_text("Refresh connections")
                            .clicked()
                        {
                            if let Err(error) = self.refresh_connections() {
                                self.state.error = Some(error.to_string());
                            }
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

        let mut save = false;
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
                save = true;
            }
        });

        if save {
            if let Some(AppModal::NewConnection(form)) = self.state.modal.take() {
                // TODO: check if all the fields are filled. we should treat empty strings as NULL
                let connection = Connection {
                    id: 0,
                    name: form.name,
                    color: form.color,
                    host: form.host,
                    port: 5432, // TODO: parse port properly
                    database: form.database,
                    username: form.username,
                };

                if let Err(error) = self.config_repository.insert(connection, &form.password) {
                    self.state.error = Some(error.to_string());
                }
                if let Err(error) = self.refresh_connections() {
                    self.state.error = Some(error.to_string());
                }
            }
        } else if response.should_close() {
            self.state.modal = None;
        }
    }

    fn render_error_modal(&mut self, ctx: &egui::Context) {
        let Some(error) = &self.state.error else {
            return;
        };

        let mut dismiss = false;
        let response = Modal::new(egui::Id::new("error_modal")).show(ctx, |ui| {
            ui.set_width(320.0);
            ui.heading("Error");
            ui.add_space(8.0);
            ui.label(error);
            ui.add_space(8.0);
            if ui.button("Close").clicked() {
                dismiss = true;
            }
        });

        if dismiss || response.should_close() {
            self.state.error = None;
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.render_sidebar(ui);

        // TODO: actions will be refactored after. for now we dont check which dialog it is.
        if self.state.modal.is_some() {
            self.render_connection_dialog(ui.ctx())
        }

        if self.state.error.is_some() {
            self.render_error_modal(ui.ctx());
        }

        egui::CentralPanel::default().show(ui, |ui| ui.heading("workspace"));
    }
}
