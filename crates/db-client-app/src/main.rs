mod app;
mod command;
mod domain;
mod ui;

use app::App;

fn main() -> eframe::Result {
    eframe::run_native(
        "Mosaic",
        eframe::NativeOptions::default(),
        Box::new(|cc| {
            ui::theme::apply(&cc.egui_ctx);
            Ok(Box::new(App::new()?))
        }),
    )
}
