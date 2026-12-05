use crate::simulation::{Disturbance, Sample, simulate};
use eframe::egui;
use egui_plot::{Legend, Line, Plot};

pub(crate) struct App {
    kp: f64,
    ki: f64,
    kd: f64,
    samples: Vec<Sample>,
    disturbance: Disturbance,
    heater_time_constant: f64,
    anti_windup_enabled: bool,
    sensor_noise_amplitude: f64,
    derivative_filter_time_constant: f64,
    reference_samples: Option<Vec<Sample>>,
    sample_count: usize,
}

impl App {
    pub(crate) fn new(kp: f64, ki: f64, kd: f64) -> Self {
        let anti_windup_enabled = true;
        let heater_time_constant = 5.0;
        let sensor_noise_amplitude = 0.1;
        let derivative_filter_time_constant = 0.0;
        let sample_count = 200;

        let disturbance = Disturbance {
            starts_at: 100.0,
            outdoor_temperature: 2.0,
        };

        let samples = simulate(
            kp,
            ki,
            kd,
            &disturbance,
            heater_time_constant,
            anti_windup_enabled,
            sensor_noise_amplitude,
            derivative_filter_time_constant,
            sample_count,
        );

        Self {
            kp,
            ki,
            kd,
            samples,
            disturbance,
            heater_time_constant,
            anti_windup_enabled,
            sensor_noise_amplitude,
            derivative_filter_time_constant,
            reference_samples: None,
            sample_count,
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

    fn heater_response_plot(&self, ui: &mut egui::Ui) {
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

    fn simulation_controls(&mut self, ui: &mut egui::Ui) -> bool {
        ui.label(egui::RichText::new("Simulation").size(14.0).strong());
        ui.add_space(8.0);
        ui.label("Number of samples");

        let changed = ui
            .add(egui::Slider::new(&mut self.sample_count, 10..=2000))
            .changed();

        ui.weak("One sample per second. More samples means a longer run.");
        changed
    }

    fn gain_controls(&mut self, ui: &mut egui::Ui) -> bool {
        ui.label(egui::RichText::new("Controller gains").size(14.0).strong());

        ui.add_space(8.0);
        ui.label("Proportional · Kp");
        let kp_changed = ui
            .add(egui::Slider::new(&mut self.kp, 0.0..=10.0))
            .changed();

        ui.add_space(8.0);
        ui.label("Integral · Ki");
        let ki_changed = ui.add(egui::Slider::new(&mut self.ki, 0.0..=5.0)).changed();

        ui.add_space(8.0);
        ui.label("Derivative · Kd");
        let kd_changed = ui.add(egui::Slider::new(&mut self.kd, 0.0..=5.0)).changed();

        ui.add_space(8.0);
        let anti_windup_changed = ui
            .checkbox(&mut self.anti_windup_enabled, "Anti-windup")
            .changed();

        kp_changed || ki_changed || kd_changed || anti_windup_changed
    }

    fn disturbance_controls(&mut self, ui: &mut egui::Ui) -> bool {
        ui.label(
            egui::RichText::new("Outdoor disturbance")
                .size(14.0)
                .strong(),
        );

        ui.label("Start time (seconds)");
        let start_changed = ui
            .add(
                egui::Slider::new(
                    &mut self.disturbance.starts_at,
                    0.0..=(self.sample_count - 1) as f64,
                )
                .step_by(1.0),
            )
            .changed();

        ui.label("Outdoor temperature afterward (°C)");
        let outdoor_changed = ui
            .add(egui::Slider::new(
                &mut self.disturbance.outdoor_temperature,
                -10.0..=30.0,
            ))
            .changed();

        ui.weak("Outdoor temperature before the disturbance: 12°C");

        start_changed || outdoor_changed
    }

    fn heater_controls(&mut self, ui: &mut egui::Ui) -> bool {
        ui.label(egui::RichText::new("Heater response").size(14.0).strong());
        ui.label("Time constant (seconds)");

        let heater_changed = ui
            .add(egui::Slider::new(
                &mut self.heater_time_constant,
                0.5..=20.0,
            ))
            .changed();

        ui.weak("Larger values mean slower heating and cooling.");

        heater_changed
    }

    fn sensor_controls(&mut self, ui: &mut egui::Ui) -> bool {
        ui.label(egui::RichText::new("Sensor noise").size(14.0).strong());
        ui.add_space(8.0);
        ui.label("Noise amplitude (±°C)");

        let noise_changed = ui
            .add(egui::Slider::new(&mut self.sensor_noise_amplitude, 0.0..=1.0).step_by(0.01))
            .changed();

        ui.weak("Zero gives a perfect sensor.");
        ui.add_space(12.0);
        ui.label("Derivative filter time constant (seconds)");

        let filter_changed = ui
            .add(
                egui::Slider::new(&mut self.derivative_filter_time_constant, 0.0..=5.0)
                    .step_by(0.1),
            )
            .changed();

        ui.weak("Zero disables filtering. Larger values smooth D but delay its response.");

        noise_changed || filter_changed
    }

    fn controls(&mut self, ui: &mut egui::Ui) {
        let simulation_changed = egui::Frame::new()
            .inner_margin(20)
            .show(ui, |ui| self.simulation_controls(ui))
            .inner;

        ui.separator();
        let gains_changed = egui::Frame::new()
            .inner_margin(20)
            .show(ui, |ui| self.gain_controls(ui))
            .inner;
        ui.separator();
        let disturbance_changed = egui::Frame::new()
            .inner_margin(20)
            .show(ui, |ui| self.disturbance_controls(ui))
            .inner;
        ui.separator();
        let heater_changed = egui::Frame::new()
            .inner_margin(20)
            .show(ui, |ui| self.heater_controls(ui))
            .inner;
        ui.separator();
        let sensor_changed = egui::Frame::new()
            .inner_margin(20)
            .show(ui, |ui| self.sensor_controls(ui))
            .inner;

        if simulation_changed
            || gains_changed
            || disturbance_changed
            || heater_changed
            || sensor_changed
        {
            self.samples = simulate(
                self.kp,
                self.ki,
                self.kd,
                &self.disturbance,
                self.heater_time_constant,
                self.anti_windup_enabled,
                self.sensor_noise_amplitude,
                self.derivative_filter_time_constant,
                self.sample_count,
            );
        }

        ui.separator();

        egui::Frame::new().inner_margin(20).show(ui, |ui| {
            ui.weak("Each adjustment reruns the simulation from the same starting conditions.");
            ui.add_space(12.0);

            if ui.button("Save reference").clicked() {
                self.reference_samples = Some(self.samples.clone());
            }

            if ui
                .add_enabled(
                    self.reference_samples.is_some(),
                    egui::Button::new("Clear reference"),
                )
                .clicked()
            {
                self.reference_samples = None;
            }

            if ui.button("Reset settings").clicked() {
                *self = Self::new(4.0, 2.0, 1.0);
            }
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::left("gain_controls")
            .exact_size(260.0)
            .resizable(false)
            .frame(egui::Frame::central_panel(ui.style()).inner_margin(0))
            .show(ui, |ui| {
                ui.spacing_mut().slider_width = 150.0;
                egui::ScrollArea::vertical()
                    .id_salt("sidebar_scroll")
                    .show(ui, |ui| {
                        self.controls(ui);
                    });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(ui.style()).inner_margin(24))
            .show(ui, |ui| {
                ui.label(egui::RichText::new("PID Explorer").size(20.0).strong());
                ui.weak(format!(
                    "Temperature control · {} samples",
                    self.samples.len()
                ));
                ui.add_space(12.0);
                ui.separator();
                ui.add_space(12.0);
                egui::ScrollArea::vertical().show(ui, |ui| {
                    self.temperature_plot(ui);
                    ui.add_space(16.0);
                    self.heater_response_plot(ui);
                    ui.add_space(16.0);
                    self.command_plot(ui);
                    ui.add_space(16.0);
                    self.contributions_plot(ui);
                });
            });
    }
}
