use eframe::egui::{self, Id, Modal};

use crate::command::{Command, Commands};

pub(crate) fn show(ctx: &egui::Context, error: &str, commands: &Commands) {
    let response = Modal::new(Id::new("error_modal")).show(ctx, |ui| {
        ui.set_width(320.0);
        ui.heading("Error");
        ui.add_space(8.0);
        ui.label(error);
        ui.add_space(8.0);
        if ui.button("Close").clicked() {
            commands.send(Command::DismissError);
        }
    });

    if response.should_close() {
        commands.send(Command::DismissError);
    }
}
