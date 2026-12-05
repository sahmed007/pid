use super::App;
use eframe::egui;
use egui_plot::{Legend, Line, Plot};

impl App {
    pub(super) fn temperature_plot(&self, ui: &mut egui::Ui) {
        let temperatures: Vec<[f64; 2]> = self
            .samples
            .iter()
            .map(|sample| [sample.time, sample.temperature])
            .collect();

        let targets: Vec<[f64; 2]> = self
            .samples
            .iter()
            .map(|sample| [sample.time, sample.target])
            .collect();

        let measurements: Vec<[f64; 2]> = self
            .samples
            .iter()
            .map(|sample| [sample.time, sample.measured_temperature])
            .collect();

        ui.label(
            egui::RichText::new("Temperature tracking")
                .size(15.0)
                .strong(),
        );
        ui.add_space(10.0);

        Plot::new("temperature_plot")
            .height(270.0)
            .legend(Legend::default())
            .x_axis_label("Time (seconds)")
            .y_axis_label("Temperature (°C)")
            .show(ui, |plot_ui| {
                plot_ui.line(Line::new("Actual temperature", temperatures));
                plot_ui.line(Line::new("Sensor reading", measurements));
                plot_ui.line(Line::new("Target", targets));

                if let Some(reference) = &self.reference_samples {
                    let points: Vec<[f64; 2]> = reference
                        .iter()
                        .map(|sample| [sample.time, sample.temperature])
                        .collect();
                    plot_ui.line(Line::new("Reference temperature", points));
                }
            });
    }

    pub(super) fn heater_response_plot(&self, ui: &mut egui::Ui) {
        let desired_rates: Vec<[f64; 2]> = self
            .samples
            .iter()
            .map(|sample| [sample.time, sample.desired_warming_rate])
            .collect();

        let actual_rates: Vec<[f64; 2]> = self
            .samples
            .iter()
            .map(|sample| [sample.time, sample.actual_warming_rate])
            .collect();

        ui.label(egui::RichText::new("Heater response").size(15.0).strong());
        ui.add_space(10.0);
        Plot::new("heater_response_plot")
            .height(240.0)
            .legend(Legend::default())
            .x_axis_label("Time (seconds)")
            .y_axis_label("Warming rate (°C/s)")
            .show(ui, |plot_ui| {
                plot_ui.line(Line::new("Desired", desired_rates));
                plot_ui.line(Line::new("Actual", actual_rates));
            });
    }

    pub(super) fn command_plot(&self, ui: &mut egui::Ui) {
        let requested_outputs: Vec<[f64; 2]> = self
            .samples
            .iter()
            .map(|sample| [sample.time, sample.output.requested])
            .collect();

        let applied_outputs: Vec<[f64; 2]> = self
            .samples
            .iter()
            .map(|sample| [sample.time, sample.output.applied])
            .collect();

        ui.label(egui::RichText::new("Heater command").size(15.0).strong());
        ui.add_space(10.0);
        Plot::new("command_plot")
            .height(240.0)
            .legend(Legend::default())
            .x_axis_label("Time (seconds)")
            .y_axis_label("Command units")
            .show(ui, |plot_ui| {
                plot_ui.line(Line::new("Requested", requested_outputs));
                plot_ui.line(Line::new("Applied", applied_outputs));
            });
    }

    pub(super) fn contributions_plot(&self, ui: &mut egui::Ui) {
        let proportionals: Vec<[f64; 2]> = self
            .samples
            .iter()
            .map(|sample| [sample.time, sample.output.proportional])
            .collect();

        let integrals: Vec<[f64; 2]> = self
            .samples
            .iter()
            .map(|sample| [sample.time, sample.output.integral])
            .collect();

        let derivatives: Vec<[f64; 2]> = self
            .samples
            .iter()
            .map(|sample| [sample.time, sample.output.derivative])
            .collect();

        ui.label(
            egui::RichText::new("P, I, and D contributions")
                .size(15.0)
                .strong(),
        );
        ui.add_space(10.0);
        Plot::new("contributions_plot")
            .height(240.0)
            .legend(Legend::default())
            .x_axis_label("Time (seconds)")
            .y_axis_label("Command units")
            .show(ui, |plot_ui| {
                plot_ui.line(Line::new("P — Proportional", proportionals));
                plot_ui.line(Line::new("I — Integral", integrals));
                plot_ui.line(Line::new("D — Derivative", derivatives));
            });
    }
}
