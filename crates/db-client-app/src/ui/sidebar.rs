use eframe::egui::{self, Color32, CornerRadius, Frame, Sense, Stroke, Vec2};

use super::theme;
use crate::command::{Command, Commands};
use crate::domain::{AppModal, ConnectionForm, State};

pub(crate) fn show(ui: &mut egui::Ui, state: &mut State, commands: &Commands) {
    let roles = theme::roles(ui.ctx());

    egui::Panel::left("sidebar")
        .resizable(true)
        .default_size(260.0)
        .min_size(160.0)
        .max_size(400.0)
        .frame(
            Frame::side_top_panel(ui.style())
                .fill(roles.panel)
                .inner_margin(egui::Margin::same(12))
                .stroke(Stroke::new(1.0, roles.border)),
        )
        .show_collapsible(ui, &mut state.sidebar_expanded, |ui| {
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("+").on_hover_text("New connection").clicked() {
                        commands.send(Command::OpenModal(AppModal::Connection(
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

                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.add(
                            egui::Label::new(egui::RichText::new("Connections").heading())
                                .truncate(),
                        );
                    });
                });
            });

            ui.separator();

            for conn in state.connections.all() {
                let indicator_color = Color32::from_hex(&conn.color).unwrap_or(roles.fg_muted);
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::click());

                if ui.is_rect_visible(rect) {
                    let bg = if response.hovered() {
                        roles.hover
                    } else {
                        Color32::TRANSPARENT
                    };
                    ui.painter().rect_filled(rect, CornerRadius::same(4), bg);

                    let dot_rect = egui::Rect::from_center_size(
                        egui::pos2(rect.left() + 14.0, rect.center().y),
                        Vec2::splat(8.0),
                    );
                    ui.painter()
                        .rect_filled(dot_rect, CornerRadius::same(2), indicator_color);

                    let galley = ui.painter().layout_no_wrap(
                        conn.name.clone(),
                        egui::TextStyle::Monospace.resolve(ui.style()),
                        roles.fg,
                    );
                    let text_pos = egui::pos2(
                        dot_rect.right() + 8.0,
                        rect.center().y - galley.size().y * 0.5,
                    );
                    ui.painter().galley(text_pos, galley, roles.fg);
                }

                if response.double_clicked() {
                    commands.send(Command::Connect(conn.id));
                }

                let is_connected = state.open_connections.contains_key(&conn.id);
                let connect_message = if is_connected { "Reconnect" } else { "Connect" };

                response.context_menu(|ui| {
                    ui.set_min_width(180.);

                    if ui.button(connect_message).clicked() {
                        commands.send(Command::Connect(conn.id));
                        ui.close();
                    }

                    if is_connected && ui.button("Disconnect").clicked() {
                        commands.send(Command::Disconnect(conn.id));
                        ui.close();
                    }

                    if ui.button("Edit").clicked() {
                        commands.send(Command::OpenModal(AppModal::Connection(
                            ConnectionForm::from(conn),
                        )));
                        ui.close();
                    }

                    if ui.button("Delete").clicked() {
                        commands.send(Command::DeleteConnection(conn.id));
                        ui.close();
                    }
                });
            }

            ui.take_available_space();
        });
}
