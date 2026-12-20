use db_client_core::CatalogNode;
use eframe::egui::{self, Color32, CornerRadius, Frame, Sense, Stroke, Vec2};

use super::theme;
use crate::command::{Command, Commands};
use crate::domain::{AppModal, ConnectionForm, State, Task, workspace::TabId};

fn catalog_node(
    ui: &mut egui::Ui,
    commands: &Commands,
    connection_id: i64,
    node: &CatalogNode,
    active_table: Option<&TabId>,
) {
    match node {
        CatalogNode::Branch { name, children } => {
            egui::CollapsingHeader::new(egui::RichText::new(name).monospace())
                .id_salt(("schema", connection_id, name))
                .show(ui, |ui| {
                    for child in children {
                        catalog_node(ui, commands, connection_id, child, active_table);
                    }
                });
        }
        CatalogNode::Table(table) => {
            let selected = active_table.is_some_and(|id| id == &TabId::table_id(table));
            let mut button =
                egui::Button::selectable(selected, egui::RichText::new(&table.name).monospace());
            if selected {
                button = button.stroke(Stroke::NONE);
            }
            if ui.add(button).clicked() {
                commands.send(Command::LoadTable(connection_id, table.clone()));
            }
        }
    }
}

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

                    if state.loading.is(&Task::LoadConnections) {
                        let _ = ui.add(egui::Spinner::new().size(14.0).color(roles.fg_muted));
                    } else if ui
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

            egui::ScrollArea::vertical()
                .id_salt("connections-scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for conn in state.connections.all() {
                        let indicator_color =
                            theme::connection_color(conn.color.as_deref(), roles.fg_muted);

                        let connection = state.workspace.get_connection(&conn.id);
                        let is_connected = connection.is_some();
                        let catalog = connection
                            .map(|connection| connection.catalog.as_slice())
                            .unwrap_or(&[]);
                        let active_table = if state.workspace.active == Some(conn.id) {
                            connection.and_then(|connection| connection.active_tab.as_ref())
                        } else {
                            None
                        };

                        let connecting = state.loading.is(&Task::Connect(conn.id));
                        let connect_message = if is_connected { "Reconnect" } else { "Connect" };

                        let mut collapsing =
                            egui::collapsing_header::CollapsingState::load_with_default_open(
                                ui.ctx(),
                                ui.make_persistent_id(("connection", conn.id)),
                                false,
                            );
                        if !is_connected && !connecting {
                            collapsing.set_open(false);
                        }

                        let header = ui.allocate_ui_with_layout(
                            Vec2::new(ui.available_width(), 32.0),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                let toggle_response = collapsing.show_toggle_button(
                                    ui,
                                    egui::collapsing_header::paint_default_icon,
                                );
                                if toggle_response.clicked() && !is_connected {
                                    commands.send(Command::Connect(conn.id));
                                }
                                let (rect, response) = ui.allocate_exact_size(
                                    Vec2::new(ui.available_width(), 32.0),
                                    Sense::click(),
                                );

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
                                    ui.painter().rect_filled(
                                        dot_rect,
                                        CornerRadius::same(2),
                                        indicator_color,
                                    );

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

                                    if connecting {
                                        let spinner_rect = egui::Rect::from_center_size(
                                            egui::pos2(rect.right() - 16.0, rect.center().y),
                                            Vec2::splat(12.0),
                                        );
                                        egui::Spinner::new()
                                            .size(12.0)
                                            .color(roles.fg_muted)
                                            .paint_at(ui, spinner_rect);
                                    }
                                }

                                if response.double_clicked() {
                                    commands.send(Command::Connect(conn.id));
                                }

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

                                response
                            },
                        );

                        let _ = collapsing.show_body_indented(&header.response, ui, |ui| {
                            for node in catalog {
                                catalog_node(ui, commands, conn.id, node, active_table);
                            }
                        });
                    }
                });
        });
}
