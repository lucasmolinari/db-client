use eframe::egui;

pub(crate) struct App {
    sidebar_expanded: bool,
}

impl App {
    pub(crate) fn new() -> Self {
        Self {
            sidebar_expanded: true,
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::left("sidebar")
            .resizable(true)
            .max_size(400.)
            .show_collapsible(ui, &mut self.sidebar_expanded, |ui| {
                ui.heading("sidebar");
                ui.take_available_space();
            });
        egui::CentralPanel::default().show(ui, |ui| ui.heading("workspace"));
    }
}
