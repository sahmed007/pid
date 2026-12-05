use super::App;
use super::icons::section_heading;
use crate::simulation::simulate;
use eframe::egui;
use egui_phosphor::regular as icons;

impl App {
    fn simulation_controls(&mut self, ui: &mut egui::Ui) -> bool {
        section_heading(ui, icons::FLASK, "Experiment", 14.0);
        ui.add_space(8.0);
        ui.label("Samples");

        let changed = ui
            .add(egui::Slider::new(
                &mut self.settings.sample_count,
                10..=2000,
            ))
            .changed();

        ui.weak(format!(
            "{} s run · 1 s sample interval",
            self.settings.sample_count
        ));
        changed
    }

    fn gain_controls(&mut self, ui: &mut egui::Ui) -> bool {
        section_heading(ui, icons::SLIDERS, "Controller gains", 14.0);

        ui.add_space(8.0);
        ui.label("Kp · Proportional");
        let kp_changed = ui
            .add(egui::Slider::new(&mut self.settings.kp, 0.0..=10.0))
            .changed();

        ui.add_space(8.0);
        ui.label("Ki · Integral");
        let ki_changed = ui
            .add(egui::Slider::new(&mut self.settings.ki, 0.0..=5.0))
            .changed();

        ui.add_space(8.0);
        ui.label("Kd · Derivative");
        let kd_changed = ui
            .add(egui::Slider::new(&mut self.settings.kd, 0.0..=5.0))
            .changed();

        ui.add_space(8.0);
        let anti_windup_changed = ui
            .checkbox(&mut self.settings.anti_windup_enabled, "Anti-windup")
            .changed();

        kp_changed || ki_changed || kd_changed || anti_windup_changed
    }

    fn disturbance_controls(&mut self, ui: &mut egui::Ui) -> bool {
        section_heading(ui, icons::WIND, "Outdoor disturbance", 14.0);

        ui.label("Change at (s)");
        let start_changed = ui
            .add(
                egui::Slider::new(
                    &mut self.settings.disturbance.starts_at,
                    0.0..=(self.settings.sample_count - 1) as f64,
                )
                .step_by(1.0),
            )
            .changed();

        ui.label("New outdoor temperature (°C)");
        let outdoor_changed = ui
            .add(egui::Slider::new(
                &mut self.settings.disturbance.outdoor_temperature,
                -10.0..=30.0,
            ))
            .changed();

        ui.weak("Starts at 12°C outdoors.");

        start_changed || outdoor_changed
    }

    fn heater_controls(&mut self, ui: &mut egui::Ui) -> bool {
        section_heading(ui, icons::THERMOMETER, "Heater response", 14.0);
        ui.label("Heater time constant (s)");

        let heater_changed = ui
            .add(egui::Slider::new(
                &mut self.settings.heater_time_constant,
                0.5..=20.0,
            ))
            .changed();

        ui.weak("Higher = slower heating and cooling.");

        heater_changed
    }

    fn sensor_controls(&mut self, ui: &mut egui::Ui) -> bool {
        section_heading(ui, icons::WAVEFORM, "Sensor & filter", 14.0);
        ui.add_space(8.0);
        ui.label("Noise amplitude (±°C)");

        let noise_changed = ui
            .add(
                egui::Slider::new(&mut self.settings.sensor_noise_amplitude, 0.0..=1.0)
                    .step_by(0.01),
            )
            .changed();

        ui.weak("Zero gives a perfect sensor.");
        ui.add_space(12.0);
        ui.label("D filter time constant (s)");

        let filter_changed = ui
            .add(
                egui::Slider::new(
                    &mut self.settings.derivative_filter_time_constant,
                    0.0..=5.0,
                )
                .step_by(0.1),
            )
            .changed();

        ui.weak("0 = off · Higher = smoother, slower D.");

        noise_changed || filter_changed
    }

    pub(super) fn controls(&mut self, ui: &mut egui::Ui) {
        let simulation_changed = egui::Frame::new()
            .inner_margin(16)
            .show(ui, |ui| self.simulation_controls(ui))
            .inner;

        ui.separator();
        let gains_changed = egui::Frame::new()
            .inner_margin(16)
            .show(ui, |ui| self.gain_controls(ui))
            .inner;
        ui.separator();
        let disturbance_changed = egui::Frame::new()
            .inner_margin(16)
            .show(ui, |ui| self.disturbance_controls(ui))
            .inner;
        ui.separator();
        let heater_changed = egui::Frame::new()
            .inner_margin(16)
            .show(ui, |ui| self.heater_controls(ui))
            .inner;
        ui.separator();
        let sensor_changed = egui::Frame::new()
            .inner_margin(16)
            .show(ui, |ui| self.sensor_controls(ui))
            .inner;

        if simulation_changed
            || gains_changed
            || disturbance_changed
            || heater_changed
            || sensor_changed
        {
            self.samples = simulate(&self.settings);
        }
    }

    pub(super) fn control_actions(&mut self, ui: &mut egui::Ui) {
        section_heading(ui, icons::ARROWS_LEFT_RIGHT, "Compare runs", 12.0);
        ui.horizontal(|ui| {
            if ui.button("Save reference").clicked() {
                self.reference_samples = Some(self.samples.clone());
            }
            if ui
                .add_enabled(self.reference_samples.is_some(), egui::Button::new("Clear"))
                .clicked()
            {
                self.reference_samples = None;
            }
        });
        ui.weak(if self.reference_samples.is_some() {
            "Reference saved · shown on temperature plot"
        } else {
            "Save a run, then adjust settings to compare."
        });
        ui.add_space(6.0);
        if ui
            .add_sized(
                [ui.available_width(), 28.0],
                egui::Button::new("Reset all settings"),
            )
            .clicked()
        {
            *self = Self::new();
        }
    }
}
