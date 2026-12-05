mod app;
mod metrics;
mod pid;
mod simulation;
use crate::app::App;

fn main() -> eframe::Result {
    eframe::run_native(
        "PID Explorer",
        eframe::NativeOptions {
            viewport: eframe::egui::ViewportBuilder::default()
                .with_inner_size([1100.0, 850.0])
                .with_min_inner_size([760.0, 520.0]),
            ..Default::default()
        },
        Box::new(|cc| {
            let mut fonts = eframe::egui::FontDefinitions::default();
            egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
            cc.egui_ctx.set_fonts(fonts);
            cc.egui_ctx.set_theme(eframe::egui::ThemePreference::Dark);
            Ok(Box::new(App::new()))
        }),
    )
}
