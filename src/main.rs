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

impl Pid {
    fn update(&mut self, target: f64, measurement: f64, dt: f64) -> f64 {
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

        self.previous_temperature = measurement;
        requested_command.clamp(self.min_output, self.max_output)
    }
}

fn main() {
    let mut target_temp = 22.0;
    let mut current_temp = 19.0;
    let dt = 1.0;
    let heat_loss_rate = 0.2;

    let mut controller = Pid {
        kp: 4.0,
        ki: 2.0,
        kd: 1.0,
        min_output: 0.0,
        max_output: 10.0,
        accumulated_error: 0.0,
        previous_temperature: current_temp,
    };

    for t in 1..=200 {
        if t == 100 {
            target_temp = 23.0;
        }

        let command = controller.update(target_temp, current_temp, dt);
        let step_temp = step_temperature(current_temp, command, heat_loss_rate, dt);
        println!("Step: {t}, Temp: {current_temp}, Command: {command}");

        current_temp = step_temp;
    }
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
