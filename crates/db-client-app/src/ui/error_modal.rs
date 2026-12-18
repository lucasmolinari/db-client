use eframe::egui::{self, Button, Id, Modal, RichText, Stroke};

use super::theme;
use crate::command::{Command, Commands};

pub(crate) fn show(ctx: &egui::Context, error: &str, commands: &Commands) {
    let roles = theme::roles(ctx);

    let response = Modal::new(Id::new("error_modal")).show(ctx, |ui| {
        ui.set_width(320.0);
        ui.heading("Error");
        ui.add_space(10.0);
        ui.label(error);
        ui.add_space(16.0);

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let close_btn = Button::new(RichText::new("Close").color(roles.fg_on_accent))
                .fill(roles.primary_action)
                .stroke(Stroke::new(1.0, roles.primary_action));
            if ui.add(close_btn).clicked() {
                commands.send(Command::DismissError);
            }
        });
    });

    if response.should_close() {
        commands.send(Command::DismissError);
    }
}
