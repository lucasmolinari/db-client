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
    let response = Modal::new(Id::new("new_connection")).show(ctx, |ui| {
        ui.heading("New connection");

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
    });

    if response.should_close() {
        commands.send(Command::CloseModal);
    }
}
