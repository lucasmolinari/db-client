mod error_modal;
mod new_connection_modal;
mod sidebar;

use crate::command::Commands;
use crate::state::{AppModal, State};
use eframe::egui;

pub(crate) fn show(ui: &mut egui::Ui, state: &mut State, commands: &Commands) {
    sidebar::show(ui, state, commands);

    if let Some(modal) = &mut state.modal {
        match modal {
            AppModal::NewConnection(form) => {
                new_connection_modal::show(ui.ctx(), form, commands, state.warning.clone())
            }
        }
    }

    if let Some(error) = &state.error {
        error_modal::show(ui.ctx(), error, commands);
    }

    egui::CentralPanel::default().show(ui, |ui| ui.heading("workspace"));
}
