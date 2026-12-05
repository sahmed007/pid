#[derive(Debug)]
pub(crate) struct Pid {
    kp: f64,
    ki: f64,
    kd: f64,
    min_output: f64,
    max_output: f64,
    accumulated_error: f64,
    previous_temperature: f64,
    anti_windup_enabled: bool,
    filtered_temperature_rate: f64,
    derivative_filter_time_constant: f64,
}

#[derive(Debug, Clone)]
pub(crate) struct ControlOutput {
    pub(crate) proportional: f64,
    pub(crate) integral: f64,
    pub(crate) derivative: f64,
    pub(crate) requested: f64,
    pub(crate) applied: f64,
}

impl Pid {
    pub(crate) fn new(
        kp: f64,
        ki: f64,
        kd: f64,
        min_output: f64,
        max_output: f64,
        initial_temperature: f64,
        anti_windup_enabled: bool,
        derivative_filter_time_constant: f64,
    ) -> Self {
        assert!(
            derivative_filter_time_constant.is_finite() && derivative_filter_time_constant >= 0.0,
            "derivative filter time constant must be finite and nonnegative"
        );

        Self {
            kp,
            ki,
            kd,
            min_output,
            max_output,
            accumulated_error: 0.0,
            previous_temperature: initial_temperature,
            anti_windup_enabled,
            filtered_temperature_rate: 0.0,
            derivative_filter_time_constant,
        }
    }

    pub(crate) fn update(&mut self, target: f64, measurement: f64, dt: f64) -> ControlOutput {
        assert!(dt.is_finite() && dt > 0.0, "dt must be finite and positive");

        let current_error = error(target, measurement);
        let temperature_rate = (measurement - self.previous_temperature) / dt;

        if self.derivative_filter_time_constant == 0.0 {
            self.filtered_temperature_rate = temperature_rate;
        } else {
            let response_fraction = 1.0 - (-dt / self.derivative_filter_time_constant).exp();
            self.filtered_temperature_rate +=
                (temperature_rate - self.filtered_temperature_rate) * response_fraction;
        }

        let derivative_command = -self.kd * self.filtered_temperature_rate;
        let proportional_command = self.kp * current_error;
        let candidate_accumulated_error = self.accumulated_error + current_error * dt;

        let candidate_command =
            proportional_command + self.ki * candidate_accumulated_error + derivative_command;

        let would_wind_up_high = candidate_command > self.max_output && current_error > 0.0;
        let would_wind_up_low = candidate_command < self.min_output && current_error < 0.0;

        if !self.anti_windup_enabled || (!would_wind_up_high && !would_wind_up_low) {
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

fn error(target: f64, current: f64) -> f64 {
    target - current
}
