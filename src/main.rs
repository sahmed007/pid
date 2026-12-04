use eframe::egui;
use egui_plot::{Legend, Line, Plot};

struct App {
    kp: f64,
    ki: f64,
    kd: f64,
    samples: Vec<Sample>,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Frame::central_panel(ui.style())
            .inner_margin(16)
            .show(ui, |ui| {
                ui.heading("PID Explorer");
                ui.label(format!("Collected {} samples", self.samples.len()));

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

                egui::ScrollArea::vertical().show(ui, |ui| {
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
                });
            });
    }
}

#[derive(Debug)]
struct Pid {
    kp: f64,
    ki: f64,
    kd: f64,
    min_output: f64,
    max_output: f64,
    accumulated_error: f64,
    previous_temperature: f64,
}

#[derive(Debug)]
struct ControlOutput {
    proportional: f64,
    integral: f64,
    derivative: f64,
    requested: f64,
    applied: f64,
}

#[derive(Debug)]
struct Sample {
    time: f64,
    target: f64,
    temperature: f64,
    output: ControlOutput,
}

impl Pid {
    fn update(&mut self, target: f64, measurement: f64, dt: f64) -> ControlOutput {
        // Calculate P, I, and D.
        // Conditionally update self.accumulated_error.
        // Save measurement in self.previous_temperature.
        // Return the clamped command.

        assert!(dt.is_finite() && dt > 0.0, "dt must be finite and positive");

        let current_error = error(target, measurement);
        let temperature_rate = (measurement - self.previous_temperature) / dt;

        let derivative_command = -self.kd * temperature_rate;
        let proportional_command = proportional(target, measurement, self.kp);
        let candidate_accumulated_error = self.accumulated_error + current_error * dt;

        let candidate_command =
            proportional_command + self.ki * candidate_accumulated_error + derivative_command;

        let would_wind_up_high = candidate_command > self.max_output && current_error > 0.0;
        let would_wind_up_low = candidate_command < self.min_output && current_error < 0.0;
        if !would_wind_up_high && !would_wind_up_low {
            self.accumulated_error = candidate_accumulated_error;
        }

        let integral_command = self.ki * self.accumulated_error;
        let requested_command = proportional_command + integral_command + derivative_command;
        let applied_command = requested_command.clamp(self.min_output, self.max_output);

        self.previous_temperature = measurement;

        ControlOutput {
            proportional: proportional_command,
            integral: integral_command,
            derivative: derivative_command,
            requested: requested_command,
            applied: applied_command,
        }
    }
}

fn main() -> eframe::Result {
    eframe::run_native(
        "PID Explorer",
        eframe::NativeOptions::default(),
        Box::new(|_cc| {
            Ok(Box::new(App {
                kp: 4.0,
                ki: 2.0,
                kd: 1.0,
                samples: simulate(4.0, 2.0, 1.0),
            }))
        }),
    )
}

fn simulate(kp: f64, ki: f64, kd: f64) -> Vec<Sample> {
    let mut target_temp = 22.0;
    let mut current_temp = 19.0;
    let dt = 1.0;
    let heat_loss_rate = 0.2;

    let mut controller = Pid {
        kp,
        ki,
        kd,
        min_output: 0.0,
        max_output: 10.0,
        accumulated_error: 0.0,
        previous_temperature: current_temp,
    };

    let mut samples: Vec<Sample> = Vec::new();

    for t in 1..=200 {
        if t == 100 {
            target_temp = 23.0;
        }

        let output = controller.update(target_temp, current_temp, dt);
        let step_temp = step_temperature(current_temp, output.applied, heat_loss_rate, dt);

        samples.push(Sample {
            time: (t - 1) as f64 * dt,
            target: target_temp,
            temperature: current_temp,
            output,
        });

        current_temp = step_temp;
    }

    samples
}

fn error(target: f64, current: f64) -> f64 {
    target - current
}

fn proportional(target: f64, current: f64, kp: f64) -> f64 {
    kp * error(target, current)
}

fn step_temperature(current: f64, command: f64, heat_loss_rate: f64, dt: f64) -> f64 {
    let heating_rate_per_unit = 0.1; // °C per second per command unit
    let warming_rate = command * heating_rate_per_unit;
    current + (warming_rate - heat_loss_rate) * dt
}
