use eframe::egui::{self, Button, Id, Modal, RichText, Stroke};

use super::theme;
use crate::command::{Command, Commands};

pub(crate) fn show(ctx: &egui::Context, id: i64, name: &str, commands: &Commands) {
    let roles = theme::roles(ctx);

    let response = Modal::new(Id::new("close_connection_modal")).show(ctx, |ui| {
        ui.set_width(320.0);
        ui.heading("Close connection?");
        ui.add_space(10.0);
        ui.label(format!("Closing this tab disconnects \"{name}\"."));
        ui.add_space(16.0);

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let close_btn = Button::new(RichText::new("Close connection").color(roles.fg_on_accent))
                .fill(roles.primary_action)
                .stroke(Stroke::new(1.0, roles.primary_action));
            if ui.add(close_btn).clicked() {
                commands.send(Command::Disconnect(id));
                commands.send(Command::CloseModal);
            }

            if ui.button("Cancel").clicked() {
                commands.send(Command::CloseModal);
            }
        });
    });

    if response.should_close() {
        commands.send(Command::CloseModal);
    }
}
