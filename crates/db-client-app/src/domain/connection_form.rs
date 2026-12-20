use db_client_core::{Color, ConnectionPassword, ConnectionRecord, ConnectionType, Hsv};

use crate::ui::theme;

#[derive(Debug, Clone)]
pub(crate) struct ConnectionForm {
    pub(crate) id: Option<i64>, // filled if editing
    pub(crate) name: String,
    pub(crate) color: Color,
    pub(crate) color_picker: ColorPickerState,
    pub(crate) host: String,
    pub(crate) port: String,
    pub(crate) database: String,
    pub(crate) username: String,
    pub(crate) password: String,
    pub(crate) password_visible: bool,
    pub(crate) connection_type: ConnectionType,
}

#[derive(Debug, Clone)]
pub(crate) struct ColorPickerState {
    pub(crate) hsv: Hsv,
    pub(crate) hex_input: String,
}

impl ColorPickerState {
    fn new(color: Color) -> Self {
        Self {
            hsv: color.to_hsv(),
            hex_input: color.to_hex(),
        }
    }

    fn set_from_color(&mut self, color: Color) {
        let mut hsv = color.to_hsv();
        if hsv.saturation <= f32::EPSILON || hsv.value <= f32::EPSILON {
            hsv.hue = self.hsv.hue;
        }
        self.hsv = hsv;
        self.hex_input = color.to_hex();
    }
}

impl Default for ConnectionForm {
    fn default() -> Self {
        let color = theme::default_connection_color();
        Self {
            id: None,
            host: "localhost".into(),
            name: String::new(),
            color,
            color_picker: ColorPickerState::new(color),
            port: "5432".into(),
            database: String::new(),
            username: String::new(),
            password: String::new(),
            password_visible: false,
            connection_type: ConnectionType::PSQL,
        }
    }
}

impl From<&ConnectionRecord> for ConnectionForm {
    fn from(connection: &ConnectionRecord) -> Self {
        let color = connection
            .color
            .as_deref()
            .and_then(Color::from_hex)
            .unwrap_or_else(theme::default_connection_color);
        Self {
            id: Some(connection.id),
            name: connection.name.clone(),
            color,
            color_picker: ColorPickerState::new(color),
            host: connection.host.clone(),
            port: connection.port.to_string(),
            database: connection.database.clone(),
            username: connection.username.clone(),
            password: String::new(),
            password_visible: false,
            connection_type: connection.connection_type.clone(),
        }
    }
}

impl ConnectionForm {
    pub(crate) fn validate(&self) -> Result<(), &'static str> {
        if self.name.trim().is_empty() {
            return Err("Name is required");
        }
        if self.host.trim().is_empty() {
            return Err("Host is required");
        }
        if self.database.trim().is_empty() {
            return Err("Database is required");
        }
        if self.username.trim().is_empty() {
            return Err("Username is required");
        }
        if self.port.trim().parse::<u16>().is_err() {
            return Err("Port should be numeric");
        }
        Ok(())
    }

    pub(crate) fn set_color(&mut self, color: Color) {
        self.color = color;
        self.color_picker.set_from_color(color);
    }

    pub(crate) fn set_color_from_hsv(&mut self) {
        let color = Color::from_hsv(self.color_picker.hsv);
        self.color = color;
        self.color_picker.hex_input = color.to_hex();
    }

    pub(crate) fn to_connection(&self) -> (ConnectionRecord, ConnectionPassword) {
        let connection = ConnectionRecord {
            id: self.id.unwrap_or(0),
            name: self.name.trim().into(),
            color: Some(self.color.to_hex()),
            host: self.host.trim().into(),
            port: self.port.trim().parse::<u16>().unwrap_or_default(),
            database: self.database.trim().into(),
            username: self.username.trim().into(),
            connection_type: self.connection_type.clone(),
        };

        let password = ConnectionPassword::new(self.password.clone());

        (connection, password)
    }
}

#[cfg(test)]
mod tests {
    use db_client_core::Color;

    use super::{ConnectionForm, ColorPickerState};

    fn valid_form() -> ConnectionForm {
        ConnectionForm {
            name: "local".into(),
            host: "localhost".into(),
            port: "5432".into(),
            database: "app".into(),
            username: "dev".into(),
            ..Default::default()
        }
    }

    #[test]
    fn default_color_is_mosaic_blue() {
        let form = valid_form();
        assert!(form.validate().is_ok());
        assert_eq!(form.color, Color::from_rgb(0x24, 0x56, 0xE6));
        assert_eq!(form.color_picker.hex_input, "#2456E6");
    }

    #[test]
    fn persists_color_as_uppercase_hex() {
        let mut form = valid_form();
        form.set_color(Color::from_rgb(0x2B, 0x5B, 0xE0));
        let (connection, _) = form.to_connection();
        assert_eq!(connection.color.as_deref(), Some("#2B5BE0"));
    }

    #[test]
    fn achromatic_color_preserves_picker_hue() {
        let mut picker = ColorPickerState::new(Color::from_rgb(0x2B, 0x5B, 0xE0));
        let hue = picker.hsv.hue;
        picker.set_from_color(Color::from_rgb(0x80, 0x80, 0x80));
        assert_eq!(picker.hsv.hue, hue);
        assert_eq!(picker.hsv.saturation, 0.0);
    }
}
