use db_client_core::{Cell, TableData};
use eframe::egui;
use egui_table::{CellInfo, HeaderCellInfo, HeaderRow, Table, TableDelegate};

use super::theme::{self, ThemeRoles};

const ROW_HEIGHT: f32 = 24.0;
const HEADER_HEIGHT: f32 = 28.0;
const COLUMN_WIDTH: f32 = 160.0;
const MIN_COLUMN_WIDTH: f32 = 60.0;
const MAX_COLUMN_WIDTH: f32 = 1200.0;
const ROW_NUMBER_WITH: f32 = 48.0;

struct DatagridDelegate<'a> {
    data: &'a TableData,
    roles: &'a ThemeRoles,
    selected_row: &'a mut Option<usize>,
    selected_cell: &'a mut Option<(usize, usize)>,
}

impl TableDelegate for DatagridDelegate<'_> {
    fn header_cell_ui(&mut self, ui: &mut egui::Ui, cell: &HeaderCellInfo) {
        // no header for the row number column
        if cell.col_range.start == 0 {
            return;
        }

        let Some(column) = self.data.columns.get(cell.col_range.start) else {
            return;
        };

        egui::Frame::NONE
            .inner_margin(egui::Margin::symmetric(8, 0))
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new(column.name.clone())
                        .monospace()
                        .strong(),
                );
            });
    }

    fn cell_ui(&mut self, ui: &mut egui::Ui, cell: &CellInfo) {
        let response = ui.interact(ui.max_rect(), ui.id(), egui::Sense::click());

        if response.clicked() {
            if cell.col_nr == 0 {
                *self.selected_cell = None;
                *self.selected_row = Some(cell.row_nr as usize);
            } else {
                *self.selected_row = None;
                *self.selected_cell = Some((cell.col_nr - 1, cell.row_nr as usize));
            }
            ui.ctx().request_repaint();
        }

        if cell.col_nr == 0 {
            egui::Frame::NONE
                .inner_margin(egui::Margin::symmetric(8, 0))
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new((cell.row_nr + 1).to_string())
                            .monospace()
                            .color(self.roles.fg_muted),
                    );
                });
            return;
        }

        let Some(value) = self
            .data
            .rows
            .get(cell.row_nr as usize)
            .and_then(|row| row.cells.get(cell.col_nr - 1))
        else {
            return;
        };

        egui::Frame::NONE
            .inner_margin(egui::Margin::symmetric(8, 0))
            .show(ui, |ui| {
                let text = match value {
                    Cell::Null => egui::RichText::new("NULL")
                        .monospace()
                        .color(self.roles.fg_muted),
                    Cell::Text(value) => egui::RichText::new(value).monospace(),
                };
                ui.add(egui::Label::new(text).truncate());
            });

        if *self.selected_cell == Some((cell.col_nr - 1, cell.row_nr as usize)) {
            ui.painter()
                .rect_filled(ui.max_rect(), 0., self.roles.selection.gamma_multiply(0.28));
        }
    }

    fn default_row_height(&self) -> f32 {
        ROW_HEIGHT
    }

    fn row_ui(&mut self, ui: &mut egui::Ui, row_nr: u64) {
        if *self.selected_row == Some(row_nr as usize) {
            ui.painter()
                .rect_filled(ui.max_rect(), 0., self.roles.selection.gamma_multiply(0.18));
        }

        let top = ui.max_rect().top();
        ui.painter().hline(
            ui.max_rect().x_range(),
            top,
            egui::Stroke::new(1.0, self.roles.border),
        );
    }
}

pub(crate) fn show(
    ui: &mut egui::Ui,
    id_salt: impl egui::AsIdSalt,
    data: &TableData,
    selected_row: &mut Option<usize>,
    selected_cell: &mut Option<(usize, usize)>,
) {
    ui.style_mut().interaction.selectable_labels = false;
    let roles = theme::roles(ui.ctx());

    *selected_row = match *selected_row {
        Some(row) if row < data.rows.len() => Some(row),
        _ => None,
    };

    *selected_cell = match *selected_cell {
        Some((x, y)) if x < data.columns.len() && y < data.rows.len() => Some((x, y)),
        _ if selected_row.is_none() => Some((0, 0)),
        _ => None,
    };

    let mut delegate = DatagridDelegate {
        data,
        roles: &roles,
        selected_row,
        selected_cell,
    };

    let mut columns = vec![
        egui_table::Column::new(COLUMN_WIDTH)
            .range(MIN_COLUMN_WIDTH..=MAX_COLUMN_WIDTH)
            .resizable(true);
        data.columns.len()
    ];
    columns.insert(0, egui_table::Column::new(ROW_NUMBER_WITH).resizable(true));

    Table::new()
        .id_salt(id_salt)
        .num_rows(data.rows.len() as u64)
        .columns(columns)
        .num_sticky_cols(1)
        .headers([HeaderRow::new(HEADER_HEIGHT)])
        .auto_size_mode(egui_table::AutoSizeMode::Never)
        .show(ui, &mut delegate);
}
