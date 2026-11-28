mod connection_modal;
mod error_modal;
mod sidebar;

use crate::command::Commands;
use crate::domain::{AppModal, State};
use eframe::egui;

pub(crate) fn show(ui: &mut egui::Ui, state: &mut State, commands: &Commands) {
    sidebar::show(ui, state, commands);

    if let Some(modal) = &mut state.modal {
        match modal {
            AppModal::Connection(form) => connection_modal::show(
                ui.ctx(),
                form,
                commands,
                state.message.clone(),
                &state.loading,
            ),
        }
    }

    if let Some(error) = &state.error {
        error_modal::show(ui.ctx(), error, commands);
    }

    egui::CentralPanel::default().show(ui, |ui| ui.heading("workspace"));
}
