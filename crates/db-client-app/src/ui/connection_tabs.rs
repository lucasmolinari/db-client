use db_client_core::ConnectionRecord;
use eframe::egui::{self, Color32, CornerRadius, Frame, Margin, Sense, Stroke, StrokeKind, Vec2};

use super::theme;
use crate::command::{Command, Commands};
use crate::domain::{AppModal, State};

pub(crate) fn show(ui: &mut egui::Ui, state: &mut State, commands: &Commands) {
    if state.workspace.connections.is_empty() {
        return;
    }

    let roles = theme::roles(ui.ctx());
    let mut selected = None;

    egui::Panel::top("connection-tabs")
        .frame(
            Frame::new()
                .fill(roles.bg)
                .inner_margin(Margin::symmetric(8, 6)),
        )
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;

                for connection in &state.workspace.connections {
                    let Some(record) = state.connections.get(connection.id) else {
                        continue;
                    };
                    let active = state.workspace.active == Some(connection.id);
                    let (response, close_response) = tab(ui, record, active);
                    if close_response.clicked() {
                        commands.send(Command::OpenModal(AppModal::CloseConnection(
                            connection.id,
                        )));
                    } else if response.clicked() {
                        selected = Some(connection.id);
                    }
                }
            });
        });

    if selected.is_some() {
        state.workspace.active = selected;
    }
}

fn tab(
    ui: &mut egui::Ui,
    record: &ConnectionRecord,
    active: bool,
) -> (egui::Response, egui::Response) {
    let roles = theme::roles(ui.ctx());
    let color = theme::connection_color(record.color.as_deref(), roles.fg_muted);
    let font = egui::TextStyle::Monospace.resolve(ui.style());
    let text_color = if active { roles.fg } else { roles.fg_muted };
    let galley = ui
        .painter()
        .layout_no_wrap(record.name.clone(), font, text_color);
    let width = galley.size().x + 62.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::click());

    let close_rect = egui::Rect::from_min_size(
        egui::pos2(rect.right() - 28.0, rect.center().y - 10.0),
        Vec2::new(20.0, 20.0),
    );
    let close_response = ui.interact(
        close_rect,
        ui.id().with(("connection-tab-close", record.id)),
        Sense::click(),
    );

    if !ui.is_rect_visible(rect) {
        return (response, close_response);
    }

    let fill = if active {
        roles.card
    } else if response.hovered() {
        roles.hover
    } else {
        Color32::TRANSPARENT
    };

    let radius = CornerRadius::ZERO;

    ui.painter().rect_filled(rect, radius, fill);

    if active {
        let accent = egui::Rect::from_min_size(rect.min, Vec2::new(rect.width(), 2.0));
        ui.painter().rect_filled(accent, radius, color);
    }

    let dot_rect = egui::Rect::from_center_size(
        egui::pos2(rect.left() + 16.0, rect.center().y),
        Vec2::splat(8.0),
    );
    ui.painter()
        .rect_filled(dot_rect, CornerRadius::same(2), color);

    let text_pos = egui::pos2(
        dot_rect.right() + 8.0,
        rect.center().y - galley.size().y * 0.5,
    );
    ui.painter().galley(text_pos, galley, text_color);

    let close_color = if close_response.hovered() {
        roles.fg
    } else {
        roles.fg_muted
    };
    let center = close_rect.center();
    let half = 4.0;
    let close_stroke = Stroke::new(1.5, close_color);
    ui.painter().line_segment(
        [
            egui::pos2(center.x - half, center.y - half),
            egui::pos2(center.x + half, center.y + half),
        ],
        close_stroke,
    );
    ui.painter().line_segment(
        [
            egui::pos2(center.x - half, center.y + half),
            egui::pos2(center.x + half, center.y - half),
        ],
        close_stroke,
    );

    if close_response.has_focus() {
        ui.painter().rect_stroke(
            close_rect.shrink(1.0),
            CornerRadius::ZERO,
            Stroke::new(1.0, roles.selection),
            StrokeKind::Inside,
        );
    }

    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.shrink(1.0),
            CornerRadius {
                nw: 5,
                ne: 5,
                sw: 0,
                se: 0,
            },
            Stroke::new(1.0, roles.selection),
            StrokeKind::Inside,
        );
    }

    (response, close_response)
}
