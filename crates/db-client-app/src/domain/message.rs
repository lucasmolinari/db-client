use eframe::egui;

#[derive(Clone, Debug)]
pub(crate) enum MessageLevel {
    Success,
    Warning,
    Error,
}

#[derive(Clone, Debug)]
pub(crate) struct Message {
    pub(crate) text: String,
    level: MessageLevel,
}

impl Message {
    pub(crate) fn success(text: String) -> Self {
        Self {
            text,
            level: MessageLevel::Success,
        }
    }
    pub(crate) fn warning(text: String) -> Self {
        Self {
            text,
            level: MessageLevel::Warning,
        }
    }
    pub(crate) fn error(text: String) -> Self {
        Self {
            text,
            level: MessageLevel::Error,
        }
    }

    pub(crate) fn color(&self) -> egui::Color32 {
        match self.level {
            MessageLevel::Success => egui::Color32::LIGHT_GREEN,
            MessageLevel::Warning => egui::Color32::YELLOW,
            MessageLevel::Error => egui::Color32::LIGHT_RED,
        }
    }
}
