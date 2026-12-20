use eframe::egui::{self, Color32, CornerRadius, Stroke, Style, Visuals};

use super::icons;

const MOSAIC_RED: Color32 = Color32::from_rgb(0xE2, 0x3A, 0x2E);
const SIGNAL_YELLOW: Color32 = Color32::from_rgb(0xF5, 0xC5, 0x18);
const MOSAIC_BLUE: Color32 = Color32::from_rgb(0x24, 0x56, 0xE6);
const SUCCESS_GREEN: Color32 = Color32::from_rgb(0x1E, 0x9E, 0x6A);
pub(crate) const PAPER: Color32 = Color32::from_rgb(0xF4, 0xEF, 0xE4);
pub(crate) const INK: Color32 = Color32::from_rgb(0x16, 0x16, 0x16);
const WARM_GRAY: Color32 = Color32::from_rgb(0x6B, 0x65, 0x5B);

const LIGHT_PANEL: Color32 = Color32::from_rgb(0xEC, 0xE6, 0xD9);
const LIGHT_CARD: Color32 = Color32::from_rgb(0xFA, 0xF7, 0xF0);
const LIGHT_HOVER: Color32 = Color32::from_rgb(0xE4, 0xDD, 0xD0);
const LIGHT_BORDER: Color32 = Color32::from_rgb(0xD6, 0xCF, 0xC1);

const DARK_PANEL: Color32 = Color32::from_rgb(0x1E, 0x1E, 0x1E);
const DARK_CARD: Color32 = Color32::from_rgb(0x25, 0x25, 0x25);
const DARK_HOVER: Color32 = Color32::from_rgb(0x2E, 0x2E, 0x2E);
const DARK_BORDER: Color32 = Color32::from_rgb(0x33, 0x31, 0x2E);
const DARK_MUTED: Color32 = Color32::from_rgb(0x9D, 0x96, 0x8B);

pub(crate) fn default_connection_color() -> db_client_core::Color {
    db_client_core::Color::from_rgb(MOSAIC_BLUE.r(), MOSAIC_BLUE.g(), MOSAIC_BLUE.b())
}

pub(crate) fn connection_color(hex: Option<&str>, fallback: Color32) -> Color32 {
    hex.and_then(|value| Color32::from_hex(value.trim()).ok())
        .unwrap_or(fallback)
}

pub(crate) struct ThemeRoles {
    pub(crate) bg: Color32,
    pub(crate) panel: Color32,
    pub(crate) card: Color32,
    pub(crate) hover: Color32,
    pub(crate) border: Color32,
    pub(crate) fg: Color32,
    pub(crate) fg_muted: Color32,
    pub(crate) fg_on_accent: Color32,
    pub(crate) primary_action: Color32,
    pub(crate) highlight: Color32,
    pub(crate) selection: Color32,
    pub(crate) success: Color32,
    pub(crate) warning: Color32,
    pub(crate) error: Color32,
}

pub(crate) fn roles(ctx: &egui::Context) -> ThemeRoles {
    roles_for(ctx.theme() == egui::Theme::Dark)
}

pub(crate) fn roles_for(dark_mode: bool) -> ThemeRoles {
    if dark_mode {
        ThemeRoles {
            bg: INK,
            panel: DARK_PANEL,
            card: DARK_CARD,
            hover: DARK_HOVER,
            border: DARK_BORDER,
            fg: PAPER,
            fg_muted: DARK_MUTED,
            fg_on_accent: LIGHT_CARD,
            primary_action: MOSAIC_RED,
            highlight: SIGNAL_YELLOW,
            selection: MOSAIC_BLUE,
            success: SUCCESS_GREEN,
            warning: SIGNAL_YELLOW,
            error: MOSAIC_RED,
        }
    } else {
        ThemeRoles {
            bg: PAPER,
            panel: LIGHT_PANEL,
            card: LIGHT_CARD,
            hover: LIGHT_HOVER,
            border: LIGHT_BORDER,
            fg: INK,
            fg_muted: WARM_GRAY,
            fg_on_accent: LIGHT_CARD,
            primary_action: MOSAIC_RED,
            highlight: SIGNAL_YELLOW,
            selection: MOSAIC_BLUE,
            success: SUCCESS_GREEN,
            warning: SIGNAL_YELLOW,
            error: MOSAIC_RED,
        }
    }
}

pub(crate) fn apply(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    icons::regular::add_to_fonts(&mut fonts);
    ctx.set_fonts(fonts);
    ctx.set_style_of(egui::Theme::Light, build_style(false));
    ctx.set_style_of(egui::Theme::Dark, build_style(true));
    ctx.options_mut(|options| {
        options.input_options.line_scroll_speed = 80.0;
    });
}

fn build_style(dark_mode: bool) -> Style {
    let roles = roles_for(dark_mode);
    let mut style = Style::default();
    let mut visuals = if dark_mode {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    let radius_sm = CornerRadius::same(4);
    let radius_md = CornerRadius::same(6);

    visuals.window_fill = roles.card;
    visuals.panel_fill = roles.panel;
    visuals.faint_bg_color = roles.panel;
    visuals.extreme_bg_color = roles.bg;
    visuals.code_bg_color = roles.panel;
    visuals.window_stroke = Stroke::new(1.0, roles.border);
    visuals.window_corner_radius = radius_md;
    visuals.menu_corner_radius = radius_sm;
    visuals.window_shadow = egui::Shadow::NONE;
    visuals.popup_shadow = egui::Shadow::NONE;

    visuals.override_text_color = Some(roles.fg);
    visuals.hyperlink_color = roles.selection;
    visuals.warn_fg_color = roles.warning;
    visuals.error_fg_color = roles.error;

    visuals.selection.bg_fill = roles.selection.gamma_multiply(0.18);
    visuals.selection.stroke = Stroke::new(1.0, roles.selection);

    visuals.widgets.noninteractive.bg_fill = roles.panel;
    visuals.widgets.noninteractive.weak_bg_fill = roles.panel;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, roles.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, roles.fg);
    visuals.widgets.noninteractive.corner_radius = radius_sm;

    visuals.widgets.inactive.bg_fill = roles.panel;
    visuals.widgets.inactive.weak_bg_fill = roles.panel;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, roles.border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, roles.fg);
    visuals.widgets.inactive.corner_radius = radius_sm;

    visuals.widgets.hovered.bg_fill = roles.hover;
    visuals.widgets.hovered.weak_bg_fill = roles.hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, roles.border);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, roles.fg);
    visuals.widgets.hovered.corner_radius = radius_sm;

    visuals.widgets.active.bg_fill = roles.card;
    visuals.widgets.active.weak_bg_fill = roles.card;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, roles.selection);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, roles.fg);
    visuals.widgets.active.corner_radius = radius_sm;

    visuals.widgets.open.bg_fill = roles.card;
    visuals.widgets.open.weak_bg_fill = roles.card;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, roles.border);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0, roles.fg);
    visuals.widgets.open.corner_radius = radius_sm;

    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    style.spacing.window_margin = egui::Margin::same(16);
    style
}
