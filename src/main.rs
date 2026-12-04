mod app;
mod pid;
mod simulation;
use crate::app::App;

fn main() -> eframe::Result {
    eframe::run_native(
        "PID Explorer",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(App::new(4.0, 2.0, 1.0)))),
    )
}
