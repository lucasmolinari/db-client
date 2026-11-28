use eframe::egui::{self, Color32, Id, Modal, TextEdit};

use crate::{
    command::{Command, Commands},
    state::ConnectionForm,
};

pub(crate) fn show(
    ctx: &egui::Context,
    form: &mut ConnectionForm,
    commands: &Commands,
    warning: Option<String>,
) {
    let title = match form.id {
        Some(_) => "Edit connection",
        None => "New connection",
    };
    let response = Modal::new(Id::new("connection_modal")).show(ctx, |ui| {
        ui.heading(title);

        ui.horizontal(|ui| {
            ui.label("Name");
            ui.text_edit_singleline(&mut form.name);
            ui.label("Database");
            ui.text_edit_singleline(&mut form.database);
        });

        ui.horizontal(|ui| {
            ui.label("Host");
            ui.text_edit_singleline(&mut form.host);
            ui.label("Port");
            ui.text_edit_singleline(&mut form.port);
        });

        ui.horizontal(|ui| {
            ui.label("Username");
            ui.text_edit_singleline(&mut form.username);
            ui.label("Password");
            ui.add(TextEdit::singleline(&mut form.password).password(true));
        });

        if let Some(w) = warning {
            ui.colored_label(Color32::LIGHT_RED, w);
        }

        if ui.button("Save").clicked() {
            let command = match form.id {
                Some(_) => Command::UpdateConnection(form.clone()),
                None => Command::SaveConnection(form.clone()),
            };
            commands.send(command);
        }

        if ui.button("Test").clicked() {
            commands.send(Command::TestConnection(form.clone()));
        }
    });

    if response.should_close() {
        commands.send(Command::CloseModal);
    }
}
