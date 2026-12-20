use db_client_core::{Color, Hsv};
use eframe::egui::{
    self, Align, Button, Color32, CornerRadius, Frame, Grid, Layout, Margin, Mesh, Painter, Popup,
    PopupCloseBehavior, Rect, RichText, Sense, Shape, Stroke, StrokeKind, TextEdit, TextStyle, Ui,
    Vec2, pos2,
};

use super::theme;
use crate::domain::ConnectionForm;

const PRESETS: [Color; 10] = [
    Color::from_rgb(0xE5, 0x48, 0x3B),
    Color::from_rgb(0xF0, 0x8A, 0x24),
    Color::from_rgb(0xF5, 0xC5, 0x18),
    Color::from_rgb(0x8B, 0xC3, 0x4A),
    Color::from_rgb(0x1E, 0x9E, 0x6A),
    Color::from_rgb(0x14, 0xB8, 0xA6),
    Color::from_rgb(0x2B, 0x5B, 0xE0),
    Color::from_rgb(0x7C, 0x4D, 0xDB),
    Color::from_rgb(0xD6, 0x40, 0x9F),
    Color::from_rgb(0x8A, 0x8F, 0x98),
];

const POPOVER_WIDTH: f32 = 236.0;
const SQUARE_HEIGHT: f32 = 130.0;
const HUE_BAR_HEIGHT: f32 = 12.0;
const HUE_HIT_HEIGHT: f32 = 20.0;
const SWATCH_CELL_HEIGHT: f32 = 34.0;
const SWATCH_RADIUS: f32 = 10.0;

pub(crate) fn show(ui: &mut Ui, form: &mut ConnectionForm, roles: &theme::ThemeRoles) {
    let response = color_button(ui, form, roles);
    let popup_id = Popup::default_response_id(&response);

    Popup::from_toggle_button_response(&response)
        .width(POPOVER_WIDTH)
        .layout(Layout::top_down(Align::Min))
        .gap(6.0)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .frame(
            Frame::new()
                .fill(roles.card)
                .stroke(Stroke::new(1.0, roles.border))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(Margin::same(12)),
        )
        .show(|ui| {
            popover(ui, form, roles, popup_id);
        });
}

fn color_button(ui: &mut Ui, form: &ConnectionForm, roles: &theme::ThemeRoles) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), 32.0),
        Sense::click(),
    );
    let open = Popup::is_id_open(ui.ctx(), Popup::default_response_id(&response));

    if ui.is_rect_visible(rect) {
        let fill = if response.hovered() {
            roles.hover
        } else {
            roles.bg
        };
        let stroke = if open || response.has_focus() {
            roles.selection
        } else {
            roles.border
        };
        ui.painter()
            .rect_filled(rect, CornerRadius::same(4), fill);
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(4),
            Stroke::new(1.0, stroke),
            StrokeKind::Inside,
        );

        let center = pos2(rect.left() + 10.0 + 9.0, rect.center().y);
        ui.painter()
            .circle_filled(center, 9.0, to_color32(form.color));

        let galley = ui.painter().layout_no_wrap(
            form.color.to_hex(),
            TextStyle::Monospace.resolve(ui.style()),
            roles.fg_muted,
        );
        let text_pos = pos2(
            center.x + 9.0 + 8.0,
            rect.center().y - galley.size().y * 0.5,
        );
        ui.painter().galley(text_pos, galley, roles.fg_muted);
    }

    response
}

fn popover(
    ui: &mut Ui,
    form: &mut ConnectionForm,
    roles: &theme::ThemeRoles,
    popup_id: egui::Id,
) {
    ui.spacing_mut().item_spacing = Vec2::new(8.0, 10.0);

    preset_grid(ui, form, roles);
    saturation_value_square(ui, form, roles);
    hue_slider(ui, form, roles);
    hex_input(ui, form, roles);

    let confirm = Button::new(RichText::new("Confirm").color(roles.fg_on_accent))
        .fill(roles.primary_action)
        .stroke(Stroke::new(1.0, roles.primary_action));
    if ui
        .add_sized([ui.available_width(), 30.0], confirm)
        .clicked()
    {
        Popup::close_id(ui.ctx(), popup_id);
    }
}

fn preset_grid(ui: &mut Ui, form: &mut ConnectionForm, roles: &theme::ThemeRoles) {
    let gap = 6.0;
    let cell_width = (ui.available_width() - gap * 4.0) / 5.0;
    Grid::new("connection_color_presets")
        .num_columns(5)
        .spacing([gap, 6.0])
        .show(ui, |ui| {
            for (index, preset) in PRESETS.iter().copied().enumerate() {
                swatch(ui, preset, form, roles, cell_width);
                if (index + 1) % 5 == 0 {
                    ui.end_row();
                }
            }
        });
}

fn swatch(
    ui: &mut Ui,
    preset: Color,
    form: &mut ConnectionForm,
    roles: &theme::ThemeRoles,
    cell_width: f32,
) {
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(cell_width, SWATCH_CELL_HEIGHT),
        Sense::click(),
    );
    let selected = form.color == preset;
    let hover = ui
        .ctx()
        .animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.12);
    let radius = SWATCH_RADIUS * (1.0 + 0.15 * hover);

    if ui.is_rect_visible(rect) {
        let center = rect.center();
        let painter = ui.painter();

        painter.circle_filled(center, radius, to_color32(preset));

        if selected {
            painter.circle_stroke(center, radius + 2.5, Stroke::new(2.0, Color32::WHITE));
        }
        if response.has_focus() {
            painter.circle_stroke(center, radius + 5.0, Stroke::new(1.5, roles.selection));
        }
    }

    if response.clicked() {
        form.set_color(preset);
    }
}

fn saturation_value_square(ui: &mut Ui, form: &mut ConnectionForm, roles: &theme::ThemeRoles) {
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), SQUARE_HEIGHT),
        Sense::click_and_drag(),
    );
    paint_saturation_value(ui.painter(), rect, form.color_picker.hsv.hue);

    if let Some(pointer) = response.interact_pointer_pos() {
        form.color_picker.hsv.saturation =
            ((pointer.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
        form.color_picker.hsv.value =
            1.0 - ((pointer.y - rect.top()) / rect.height()).clamp(0.0, 1.0);
        form.set_color_from_hsv();
    }

    if ui.is_rect_visible(rect) {
        {
            let hsv = form.color_picker.hsv;
            let knob = pos2(
                rect.left() + hsv.saturation * rect.width(),
                rect.top() + (1.0 - hsv.value) * rect.height(),
            );
            paint_knob(ui.painter(), knob);
        }
        if response.has_focus() {
            ui.painter().rect_stroke(
                rect,
                CornerRadius::same(4),
                Stroke::new(1.5, roles.selection),
                StrokeKind::Inside,
            );
        }
    }
}

fn hue_slider(ui: &mut Ui, form: &mut ConnectionForm, roles: &theme::ThemeRoles) {
    let (outer_rect, response) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), HUE_HIT_HEIGHT),
        Sense::click_and_drag(),
    );
    let bar = Rect::from_center_size(
        outer_rect.center(),
        Vec2::new(outer_rect.width(), HUE_BAR_HEIGHT),
    );
    paint_hue(ui.painter(), bar);

    if let Some(pointer) = response.interact_pointer_pos() {
        form.color_picker.hsv.hue =
            ((pointer.x - bar.left()) / bar.width()).clamp(0.0, 1.0);
        form.set_color_from_hsv();
    }

    if ui.is_rect_visible(outer_rect) {
        {
            let knob = pos2(
                bar.left() + form.color_picker.hsv.hue * bar.width(),
                bar.center().y,
            );
            paint_knob(ui.painter(), knob);
        }
        if response.has_focus() {
            ui.painter().rect_stroke(
                outer_rect,
                CornerRadius::same(4),
                Stroke::new(1.5, roles.selection),
                StrokeKind::Inside,
            );
        }
    }
}

fn hex_input(ui: &mut Ui, form: &mut ConnectionForm, roles: &theme::ThemeRoles) {
    let invalid = !form.color_picker.hex_input.trim().is_empty()
        && Color::from_hex(&form.color_picker.hex_input).is_none();
    let response = ui.add(
        TextEdit::singleline(&mut form.color_picker.hex_input)
            .hint_text("#RRGGBB")
            .desired_width(ui.available_width())
            .margin(Margin::symmetric(8, 6))
            .font(TextStyle::Monospace),
    );

    if invalid {
        ui.painter().rect_stroke(
            response.rect,
            CornerRadius::same(4),
            Stroke::new(1.0, roles.error),
            StrokeKind::Inside,
        );
    }

    if response.changed()
        && let Some(color) = Color::from_hex(&form.color_picker.hex_input)
    {
        form.set_color(color);
    }
}

fn paint_saturation_value(painter: &Painter, rect: Rect, hue: f32) {
    const COLUMNS: usize = 16;
    const ROWS: usize = 8;
    let mut mesh = Mesh::default();

    for row in 0..=ROWS {
        let value = 1.0 - row as f32 / ROWS as f32;
        let y = rect.top() + rect.height() * row as f32 / ROWS as f32;
        for column in 0..=COLUMNS {
            let saturation = column as f32 / COLUMNS as f32;
            let x = rect.left() + rect.width() * saturation;
            let color = Color::from_hsv(Hsv {
                hue,
                saturation,
                value,
            });
            mesh.colored_vertex(pos2(x, y), to_color32(color));
        }
    }

    let stride = COLUMNS + 1;
    for row in 0..ROWS {
        for column in 0..COLUMNS {
            let top_left = row * stride + column;
            let top_right = top_left + 1;
            let bottom_left = top_left + stride;
            let bottom_right = bottom_left + 1;
            mesh.add_triangle(top_left as u32, top_right as u32, bottom_right as u32);
            mesh.add_triangle(top_left as u32, bottom_right as u32, bottom_left as u32);
        }
    }

    painter.add(Shape::mesh(mesh));
}

fn paint_hue(painter: &Painter, rect: Rect) {
    const SEGMENTS: usize = 24;
    let mut mesh = Mesh::default();

    for index in 0..=SEGMENTS {
        let hue = index as f32 / SEGMENTS as f32;
        let x = rect.left() + rect.width() * hue;
        let color = Color::from_hsv(Hsv {
            hue,
            saturation: 1.0,
            value: 1.0,
        });
        let color = to_color32(color);
        mesh.colored_vertex(pos2(x, rect.top()), color);
        mesh.colored_vertex(pos2(x, rect.bottom()), color);

        if index < SEGMENTS {
            let top = (index * 2) as u32;
            let bottom = top + 1;
            let next_top = top + 2;
            let next_bottom = top + 3;
            mesh.add_triangle(top, next_top, next_bottom);
            mesh.add_triangle(top, next_bottom, bottom);
        }
    }

    painter.add(Shape::mesh(mesh));
}

fn paint_knob(painter: &Painter, center: egui::Pos2) {
    painter.circle_filled(center, 5.0, Color32::WHITE);
    painter.circle_stroke(center, 5.0, Stroke::new(1.5, theme::INK));
}

fn to_color32(color: Color) -> Color32 {
    let (red, green, blue) = color.channels();
    Color32::from_rgb(red, green, blue)
}
