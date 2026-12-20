use db_client_core::ConnectionType;
use eframe::egui::{
    self, Button, ComboBox, CornerRadius, Frame, Grid, Id, Modal, RichText, Stroke, TextEdit,
    TextStyle,
};

use super::{color_picker, theme};
use crate::{
    command::{Command, Commands},
    domain::{ConnectionForm, Loading, Message, Task},
};

pub(crate) fn show(
    ctx: &egui::Context,
    form: &mut ConnectionForm,
    commands: &Commands,
    message: Option<Message>,
    loading: &Loading,
) {
    let roles = theme::roles(ctx);
    let title = match form.id {
        Some(_) => "Edit connection",
        None => "New connection",
    };
    let testing = loading.is(&Task::TestConnection);

    let response = Modal::new(Id::new("connection_modal")).show(ctx, |ui| {
        ui.set_width(400.0);
        ui.heading(title);
        ui.add_space(12.0);

        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.label(RichText::new("Connection type").color(roles.fg_muted));
            ComboBox::from_id_salt("connection_type")
                .width(ui.available_width())
                .selected_text(form.connection_type.to_string())
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut form.connection_type,
                        ConnectionType::PSQL,
                        ConnectionType::PSQL.to_string(),
                    );
                });
        });

        ui.add_space(12.0);
        let col_width = (ui.available_width() - 12.0) * 0.5;
        let input_margin = egui::Margin::symmetric(8, 6);
        Grid::new("connection_form_grid")
            .num_columns(2)
            .spacing([12.0, 10.0])
            .show(ui, |ui| {
                form_field(ui, col_width, "Name", roles.fg_muted, |ui| {
                    ui.add(
                        TextEdit::singleline(&mut form.name)
                            .desired_width(col_width)
                            .margin(input_margin)
                            .font(TextStyle::Monospace),
                    );
                });
                form_field(ui, col_width, "Color", roles.fg_muted, |ui| {
                    color_picker::show(ui, form, &roles);
                });
                ui.end_row();

                form_field(ui, col_width, "Host", roles.fg_muted, |ui| {
                    ui.add(
                        TextEdit::singleline(&mut form.host)
                            .desired_width(col_width)
                            .margin(input_margin)
                            .font(TextStyle::Monospace),
                    );
                });
                form_field(ui, col_width, "Port", roles.fg_muted, |ui| {
                    ui.add(
                        TextEdit::singleline(&mut form.port)
                            .desired_width(col_width)
                            .margin(input_margin)
                            .font(TextStyle::Monospace),
                    );
                });
                ui.end_row();

                form_field(ui, col_width, "Database", roles.fg_muted, |ui| {
                    ui.add(
                        TextEdit::singleline(&mut form.database)
                            .desired_width(col_width)
                            .margin(input_margin)
                            .font(TextStyle::Monospace),
                    );
                });
                form_field(ui, col_width, "Username", roles.fg_muted, |ui| {
                    ui.add(
                        TextEdit::singleline(&mut form.username)
                            .desired_width(col_width)
                            .margin(input_margin)
                            .font(TextStyle::Monospace),
                    );
                });
                ui.end_row();
            });

        ui.add_space(10.0);
        form_field(ui, ui.available_width(), "Password", roles.fg_muted, |ui| {
            ui.add(
                TextEdit::singleline(&mut form.password)
                    .password(true)
                    .desired_width(ui.available_width())
                    .margin(input_margin)
                    .font(TextStyle::Monospace),
            );
        });

        if let Some(msg) = message {
            ui.add_space(12.0);
            let msg_color = msg.color(ctx);
            Frame::new()
                .fill(roles.panel)
                .stroke(Stroke::new(1.0, msg_color))
                .corner_radius(CornerRadius::same(4))
                .inner_margin(egui::Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.colored_label(msg_color, msg.text);
                });
        }

        ui.add_space(16.0);

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let save_btn = Button::new(RichText::new("Save").color(roles.fg_on_accent))
                .fill(roles.primary_action)
                .stroke(Stroke::new(1.0, roles.primary_action));
            if ui.add_enabled(!testing, save_btn).clicked() {
                let command = match form.id {
                    Some(_) => Command::UpdateConnection(form.clone()),
                    None => Command::SaveConnection(form.clone()),
                };
                commands.send(command);
            }

            if ui.add_enabled(!testing, Button::new("Test")).clicked() {
                commands.send(Command::TestConnection(form.clone()));
            }

            if ui.button("Cancel").clicked() {
                commands.send(Command::CloseModal);
            }

            if testing {
                ui.spinner();
            }
        });
    });

    if response.should_close() {
        commands.send(Command::CloseModal);
    }
}

fn form_field(
    ui: &mut egui::Ui,
    width: f32,
    label: &str,
    label_color: egui::Color32,
    add_input: impl FnOnce(&mut egui::Ui),
) {
    ui.vertical(|ui| {
        ui.set_width(width);
        ui.spacing_mut().item_spacing.y = 4.0;
        ui.label(RichText::new(label).color(label_color));
        add_input(ui);
    });
}
