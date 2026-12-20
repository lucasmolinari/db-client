use eframe::egui::{self, Color32, CornerRadius, Frame, Margin, Sense, Stroke, StrokeKind, Vec2};

use super::theme;
use crate::domain::{State, workspace::Tab};

pub(crate) fn show(ui: &mut egui::Ui, state: &mut State) {
    let Some(connection_id) = state.workspace.active else {
        return;
    };
    let Some(connection) = state.workspace.get_connection(&connection_id) else {
        return;
    };
    if connection.tabs.is_empty() {
        return;
    }

    let roles = theme::roles(ui.ctx());
    let color = state
        .connections
        .get(connection_id)
        .map(|record| theme::connection_color(record.color.as_deref(), roles.fg_muted))
        .unwrap_or(roles.fg_muted);
    let mut selected = None;
    let mut closing = None;

    egui::Panel::top("item-tabs")
        .frame(
            Frame::new()
                .fill(roles.panel)
                .inner_margin(Margin::symmetric(8, 6)),
        )
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;

                for tab in &connection.tabs {
                    let active = connection.active_tab.as_ref() == Some(&tab.id);
                    let (response, close_response) = tab_ui(ui, tab, active, color);
                    if close_response.clicked() {
                        closing = Some(tab.id.clone());
                    } else if response.clicked() {
                        selected = Some(tab.id.clone());
                    }
                }
            });
        });

    if let Some(id) = closing {
        state.workspace.close_tab(&connection_id, &id);
    } else if let Some(id) = selected
        && let Some(connection) = state.workspace.get_mutable_connection(&connection_id)
    {
        connection.active_tab = Some(id);
    }
}

fn tab_ui(
    ui: &mut egui::Ui,
    tab: &Tab,
    active: bool,
    color: Color32,
) -> (egui::Response, egui::Response) {
    let roles = theme::roles(ui.ctx());
    let font = egui::TextStyle::Monospace.resolve(ui.style());
    let text_color = if active { roles.fg } else { roles.fg_muted };
    let galley = ui
        .painter()
        .layout_no_wrap(tab.title().to_owned(), font, text_color);
    let width = galley.size().x + 46.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::click());

    let close_rect = egui::Rect::from_min_size(
        egui::pos2(rect.right() - 28.0, rect.center().y - 10.0),
        Vec2::new(20.0, 20.0),
    );
    let close_response = ui.interact(
        close_rect,
        ui.id().with(("item-tab-close", &tab.id)),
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

    let text_pos = egui::pos2(rect.left() + 12.0, rect.center().y - galley.size().y * 0.5);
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
