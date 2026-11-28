use db_client_core::connections::ConnectionType;
use eframe::egui::{self, ComboBox, Id, Modal, TextEdit};

use crate::{
    command::{Command, Commands},
    domain::{ConnectionForm, Message},
};

pub(crate) fn show(
    ctx: &egui::Context,
    form: &mut ConnectionForm,
    commands: &Commands,
    message: Option<Message>,
) {
    let title = match form.id {
        Some(_) => "Edit connection",
        None => "New connection",
    };
    let response = Modal::new(Id::new("connection_modal")).show(ctx, |ui| {
        ui.heading(title);

        ui.horizontal(|ui| {
            ui.label("Connection Type");
            ComboBox::from_id_salt("connection_type")
                .selected_text(form.connection_type.to_string())
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut form.connection_type,
                        ConnectionType::PSQL,
                        ConnectionType::PSQL.to_string(),
                    );
                });
        });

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

        if let Some(msg) = message {
            ui.colored_label(msg.color(), msg.text);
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
