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

                ui.horizontal(|ui| {
                    let width = ui.available_width() - 32. - ui.spacing().item_spacing.x;

                    ui.add_sized(
                        [width, 32.],
                        Button::new(&conn.name).fill(color.gamma_multiply(0.2)),
                    );

                    if ui
                        .add_sized([32., 32.], Button::new("X"))
                        .on_hover_text("Delete connection")
                        .clicked()
                    {
                        commands.send(Command::DeleteConnection(conn.id));
                    }
                });
            }

            ui.take_available_space();
        });
}
