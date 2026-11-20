use eframe::egui;
use db_client_core::connections::Connection;

pub(crate) struct App {
    sidebar_expanded: bool,
    connections: Vec<Connection>,
}

impl App {
    pub(crate) fn new() -> Self {
        Self {
            sidebar_expanded: true,
            // TODO: actually get the connections
            connections: vec![
                Connection { name: "Local".into(), color: "#7d9b76".into() },
                Connection { name: "Prod".into(), color: "#b56bbd61".into() },
                Connection { name: "Dev".into(), color: "#700b76".into() },
            ],
        }
    }

    fn render_sidebar(&mut self, ui: &mut egui::Ui){
        egui::Panel::left("sidebar")
            .resizable(true)
            .max_size(400.)
            .show_collapsible(ui, &mut self.sidebar_expanded, |ui| {
                // sidebar header
                ui.horizontal(|ui| {
                    ui.heading("Connections");
                    ui.with_layout(
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            ui.add(
                                egui::Button::new("+")
                                    .min_size(egui::vec2(28.0, 28.0)),
                            ).on_hover_text("New connection");
                        },
                    );
                });

                ui.separator();

                // connection list
                for conn in &self.connections {
                    let color = egui::Color32::from_hex(&conn.color).unwrap_or(egui::Color32::GRAY);
                    ui.add(
                        egui::Button::new(&conn.name)
                            .fill(color.gamma_multiply(0.2))
                            .min_size(egui::vec2(ui.available_width(), 32.))
                    );
                }

                ui.take_available_space();
            });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.render_sidebar(ui);

        egui::CentralPanel::default().show(ui, |ui| ui.heading("workspace"));
    }
}
