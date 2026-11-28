mod app;
mod command;
mod domain;
mod ui;

use app::App;

fn main() -> eframe::Result {
    eframe::run_native(
        "db client",
        eframe::NativeOptions::default(),
        Box::new(|_| Ok(Box::new(App::new()?))),
    )
}
