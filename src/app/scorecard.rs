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

        let cards = [
            (
                "Maximum overshoot",
                current.max_overshoot,
                reference.as_ref().map(|value| value.max_overshoot),
                "°C",
            ),
            (
                "Mean absolute error",
                current.mean_absolute_error,
                reference.as_ref().map(|value| value.mean_absolute_error),
                "°C",
            ),
            (
                "Final absolute error",
                current.final_absolute_error,
                reference.as_ref().map(|value| value.final_absolute_error),
                "°C",
            ),
            (
                "Time at output limits",
                current.output_limit_percentage,
                reference
                    .as_ref()
                    .map(|value| value.output_limit_percentage),
                "%",
            ),
        ];

        let column_count = if ui.available_width() >= 720.0 { 4 } else { 2 };

        for (row_index, row) in cards.chunks(column_count).enumerate() {
            if row_index > 0 {
                ui.add_space(12.0);
            }

            ui.columns(column_count, |columns| {
                for (column, &(title, value, reference_value, unit)) in columns.iter_mut().zip(row)
                {
                    metric_card(column, title, value, reference_value, unit);
                }
            });
        }
    }
}

fn metric_card(ui: &mut egui::Ui, title: &str, current: f64, reference: Option<f64>, unit: &str) {
    egui::Frame::new()
        .fill(ui.visuals().faint_bg_color)
        .corner_radius(6)
        .inner_margin(12)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new(title).size(12.0).weak());
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(format!("{current:.3} {unit}"))
                    .size(20.0)
                    .strong(),
            );
            ui.label(egui::RichText::new("Current run").size(11.0).weak());
            ui.add_space(6.0);
            let reference_text = match reference {
                Some(value) => format!("Reference  {value:.3} {unit}"),
                None => "Reference  —".to_owned(),
            };
            ui.label(egui::RichText::new(reference_text).size(11.0).weak());
        });
}
