use eframe::egui::{self, Button, Color32};

use crate::command::{Command, Commands};
use crate::state::{AppModal, ConnectionForm, State};

pub(crate) fn show(ui: &mut egui::Ui, state: &mut State, commands: &Commands) {
    egui::Panel::left("sidebar")
        .resizable(true)
        .max_size(400.0)
        .show_collapsible(ui, &mut state.sidebar_expanded, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Connections");

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("+").on_hover_text("New connection").clicked() {
                        commands.send(Command::OpenModal(AppModal::NewConnection(
                            ConnectionForm::default(),
                        )));
                    }

                    if ui
                        .button("⟳")
                        .on_hover_text("Refresh connections")
                        .clicked()
                    {
                        commands.send(Command::RefreshConnections);
                    }
                });
            });

            ui.separator();

            for conn in &state.connections {
                let color = Color32::from_hex(&conn.color).unwrap_or(Color32::GRAY);
                ui.add_sized(
                    [ui.available_width(), 32.0],
                    Button::new(&conn.name).fill(color.gamma_multiply(0.2)),
                );
            }

            ui.take_available_space();
        });
}
