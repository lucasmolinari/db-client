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

    pub(crate) fn color(&self, ctx: &egui::Context) -> egui::Color32 {
        let roles = crate::ui::theme::roles(ctx);
        match self.level {
            MessageLevel::Success => roles.success,
            MessageLevel::Warning => roles.warning,
            MessageLevel::Error => roles.error,
        }
    }
}
