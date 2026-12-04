use crate::simulation::{Sample, simulate};
use eframe::egui;
use egui_plot::{Legend, Line, Plot};

pub(crate) struct App {
    kp: f64,
    ki: f64,
    kd: f64,
    samples: Vec<Sample>,
}

impl App {
    pub(crate) fn new(kp: f64, ki: f64, kd: f64) -> Self {
        Self {
            kp,
            ki,
            kd,
            samples: simulate(kp, ki, kd),
        }
    }

    fn temperature_plot(&self, ui: &mut egui::Ui) {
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

        ui.heading("Temperature tracking");
        Plot::new("temperature_plot")
            .height(280.0)
            .legend(Legend::default())
            .x_axis_label("Time (seconds)")
            .y_axis_label("Temperature (°C)")
            .show(ui, |plot_ui| {
                plot_ui.line(Line::new("Measured temperature", temperatures));
                plot_ui.line(Line::new("Target", targets));
            });
    }

    fn command_plot(&self, ui: &mut egui::Ui) {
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

        ui.heading("Heater command");
        Plot::new("command_plot")
            .height(280.0)
            .legend(Legend::default())
            .x_axis_label("Time (seconds)")
            .y_axis_label("Command units")
            .show(ui, |plot_ui| {
                plot_ui.line(Line::new("Requested", requested_outputs));
                plot_ui.line(Line::new("Applied", applied_outputs));
            });
    }

    fn contributions_plot(&self, ui: &mut egui::Ui) {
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

        ui.heading("P, I, and D contributions");
        Plot::new("contributions_plot")
            .height(280.0)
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

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Frame::central_panel(ui.style())
            .inner_margin(16)
            .show(ui, |ui| {
                ui.heading("PID Explorer");
                ui.label(format!("Collected {} samples", self.samples.len()));
                egui::ScrollArea::vertical().show(ui, |ui| {
                    self.temperature_plot(ui);
                    self.command_plot(ui);
                    self.contributions_plot(ui);
                });
            });
    }
}
