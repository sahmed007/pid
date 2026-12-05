use super::App;
use crate::simulation::simulate;
use eframe::egui;

impl App {
    fn simulation_controls(&mut self, ui: &mut egui::Ui) -> bool {
        ui.label(egui::RichText::new("Simulation").size(14.0).strong());
        ui.add_space(8.0);
        ui.label("Number of samples");

        let changed = ui
            .add(egui::Slider::new(
                &mut self.settings.sample_count,
                10..=2000,
            ))
            .changed();

        ui.weak("One sample per second. More samples means a longer run.");
        changed
    }

    fn gain_controls(&mut self, ui: &mut egui::Ui) -> bool {
        ui.label(egui::RichText::new("Controller gains").size(14.0).strong());

        ui.add_space(8.0);
        ui.label("Proportional · Kp");
        let kp_changed = ui
            .add(egui::Slider::new(&mut self.settings.kp, 0.0..=10.0))
            .changed();

        ui.add_space(8.0);
        ui.label("Integral · Ki");
        let ki_changed = ui
            .add(egui::Slider::new(&mut self.settings.ki, 0.0..=5.0))
            .changed();

        ui.add_space(8.0);
        ui.label("Derivative · Kd");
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
        ui.label(
            egui::RichText::new("Outdoor disturbance")
                .size(14.0)
                .strong(),
        );

        ui.label("Start time (seconds)");
        let start_changed = ui
            .add(
                egui::Slider::new(
                    &mut self.settings.disturbance.starts_at,
                    0.0..=(self.settings.sample_count - 1) as f64,
                )
                .step_by(1.0),
            )
            .changed();

        ui.label("Outdoor temperature afterward (°C)");
        let outdoor_changed = ui
            .add(egui::Slider::new(
                &mut self.settings.disturbance.outdoor_temperature,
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
                &mut self.settings.heater_time_constant,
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
            .add(
                egui::Slider::new(&mut self.settings.sensor_noise_amplitude, 0.0..=1.0)
                    .step_by(0.01),
            )
            .changed();

        ui.weak("Zero gives a perfect sensor.");
        ui.add_space(12.0);
        ui.label("Derivative filter time constant (seconds)");

        let filter_changed = ui
            .add(
                egui::Slider::new(
                    &mut self.settings.derivative_filter_time_constant,
                    0.0..=5.0,
                )
                .step_by(0.1),
            )
            .changed();

        ui.weak("Zero disables filtering. Larger values smooth D but delay its response.");

        noise_changed || filter_changed
    }

    pub(super) fn controls(&mut self, ui: &mut egui::Ui) {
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
            self.samples = simulate(&self.settings);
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
                *self = Self::new();
            }
        });
    }
}
