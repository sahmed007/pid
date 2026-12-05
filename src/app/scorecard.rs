use super::App;
use crate::metrics;
use eframe::egui;

impl App {
    pub(super) fn scorecard(&self, ui: &mut egui::Ui) {
        let Some(current) = metrics::calculate(&self.samples) else {
            return;
        };
        let reference = self
            .reference_samples
            .as_deref()
            .and_then(metrics::calculate);

        ui.columns(2, |columns| {
            metric_card(
                &mut columns[0],
                "Maximum overshoot",
                current.max_overshoot,
                reference.as_ref().map(|value| value.max_overshoot),
            );
            metric_card(
                &mut columns[1],
                "Mean absolute error",
                current.mean_absolute_error,
                reference.as_ref().map(|value| value.mean_absolute_error),
            );
        });
    }
}

fn metric_card(ui: &mut egui::Ui, title: &str, current: f64, reference: Option<f64>) {
    egui::Frame::new()
        .fill(ui.visuals().faint_bg_color)
        .corner_radius(6)
        .inner_margin(12)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new(title).size(12.0).weak());
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(format!("{current:.3} °C"))
                    .size(20.0)
                    .strong(),
            );
            ui.label(egui::RichText::new("Current run").size(11.0).weak());
            ui.add_space(6.0);
            let reference_text = match reference {
                Some(value) => format!("Reference  {value:.3} °C"),
                None => "Reference  —".to_owned(),
            };
            ui.label(egui::RichText::new(reference_text).size(11.0).weak());
        });
}
