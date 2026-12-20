use super::{
    close_connection_modal, connection_modal, connection_tabs, datagrid, error_modal, item_tabs,
    sidebar, theme,
};
use crate::command::Commands;
use crate::domain::{
    AppModal, State,
    workspace::{Tab, TabView},
};
use eframe::egui::{self, CornerRadius, Frame, RichText, Vec2};

pub(crate) fn show(ui: &mut egui::Ui, state: &mut State, commands: &Commands) {
    let roles = theme::roles(ui.ctx());

    sidebar::show(ui, state, commands);
    connection_tabs::show(ui, state, commands);
    item_tabs::show(ui, state);

    if let Some(modal) = &mut state.modal {
        match modal {
            AppModal::Connection(form) => connection_modal::show(
                ui.ctx(),
                form,
                commands,
                state.message.clone(),
                &state.loading,
            ),
            AppModal::CloseConnection(id) => {
                let name = state
                    .connections
                    .get(*id)
                    .map(|connection| connection.name.as_str())
                    .unwrap_or("connection");
                close_connection_modal::show(ui.ctx(), *id, name, commands);
            }
        }
    }

    if let Some(error) = &state.error {
        error_modal::show(ui.ctx(), error, commands);
    }

    egui::CentralPanel::default()
        .frame(Frame::central_panel(ui.style()).fill(roles.bg))
        .show(ui, |ui| {
            let active_tab = state.workspace.active.and_then(|connection_id| {
                let connection = state.workspace.get_mutable_connection(&connection_id)?;
                let active_tab = connection.active_tab.as_ref()?;
                connection.tabs.iter_mut().find(|tab| &tab.id == active_tab)
            });

            if let Some(tab) = active_tab {
                let Tab { id, view } = tab;
                let TabView::Table(table) = view;
                datagrid::show(
                    ui,
                    ("table-datagrid", id),
                    &table.data,
                    &mut table.selected_row,
                    &mut table.selected_cell,
                );
                return;
            }

            let hint = if state.workspace.active.is_some() {
                "Select a table from the sidebar."
            } else {
                "Select a saved connection from the sidebar or create a new one."
            };

            ui.centered_and_justified(|ui| {
                ui.vertical_centered(|ui| {
                    let available_height = ui.available_height();
                    ui.add_space((available_height * 0.38).max(0.0));

                    let (accent_rect, _) =
                        ui.allocate_exact_size(Vec2::new(28.0, 4.0), egui::Sense::hover());
                    ui.painter()
                        .rect_filled(accent_rect, CornerRadius::same(2), roles.highlight);

                    ui.add_space(10.0);
                    ui.heading("Workspace");
                    ui.add_space(4.0);
                    ui.label(RichText::new(hint).color(roles.fg_muted));
                });
            });
        });
}
