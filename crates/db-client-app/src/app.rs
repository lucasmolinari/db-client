use eframe::egui;
use egui::{Button, Color32};

use db_client_core::connections::{Connection, ConnectionRepository};
use db_client_store::{SQLiteConnectionRepository, StoreError};

pub(crate) struct App {
    sidebar_expanded: bool,
    connections: Vec<Connection>,
    config_repository: SQLiteConnectionRepository,
}

impl App {
    pub(crate) fn new() -> Result<Self, StoreError> {
        let config_repository = SQLiteConnectionRepository::open()?;
        let connections = config_repository.list()?;

        Ok(Self {
            sidebar_expanded: true,
            connections,
            config_repository,
        })
    }

    fn refresh_connections(&mut self) -> Result<(), StoreError> {
        self.connections = self.config_repository.list()?;
        Ok(())
    }

    fn render_sidebar(&mut self, ui: &mut egui::Ui) {
        let mut sidebar_expanded = self.sidebar_expanded;

        egui::Panel::left("sidebar")
            .resizable(true)
            .max_size(400.0)
            .show_collapsible(ui, &mut sidebar_expanded, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("Connections");

                    ui.with_layout(
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {

                            // TODO: listen for action
                            ui.button("+").on_hover_text("New connection");

                            if ui
                                .button("⟳")
                                .on_hover_text("Refresh connections")
                                .clicked()
                            {
                                // TODO: display the error message in a dialog
                                if let Err(error) = self.refresh_connections() {
                                    eprintln!("Refresh failed: {error}");
                                }
                            }
                        },
                    );
                });

                ui.separator();

                for conn in &self.connections {
                    let color = Color32::from_hex(&conn.color)
                        .unwrap_or(Color32::GRAY);
                    ui.add_sized(
                        [ui.available_width(), 32.0],
                        Button::new(&conn.name).fill(color.gamma_multiply(0.2)),
                    );
                }

                ui.take_available_space();
            });

        self.sidebar_expanded = sidebar_expanded;
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.render_sidebar(ui);

        egui::CentralPanel::default().show(ui, |ui| ui.heading("workspace"));
    }
}
