use db_client_core::ConnectionRecord;
use eframe::egui::{self, Color32, CornerRadius, Frame, Margin, Sense, Stroke, StrokeKind, Vec2};

use super::theme;
use crate::domain::State;

pub(crate) fn show(ui: &mut egui::Ui, state: &mut State) {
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
                    if tab(ui, record, active).clicked() {
                        selected = Some(connection.id);
                    }
                }
            });
        });

    if selected.is_some() {
        state.workspace.active = selected;
    }
}

fn tab(ui: &mut egui::Ui, record: &ConnectionRecord, active: bool) -> egui::Response {
    let roles = theme::roles(ui.ctx());
    let color = Color32::from_hex(&record.color).unwrap_or(roles.fg_muted);
    let font = egui::TextStyle::Monospace.resolve(ui.style());
    let text_color = if active { roles.fg } else { roles.fg_muted };
    let galley = ui
        .painter()
        .layout_no_wrap(record.name.clone(), font, text_color);
    let width = galley.size().x + 40.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::click());

    if !ui.is_rect_visible(rect) {
        return response;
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

    response
}
