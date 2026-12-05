#[derive(Debug, Clone)]
pub(crate) struct PidSettings {
    pub(crate) kp: f64,
    pub(crate) ki: f64,
    pub(crate) kd: f64,
    pub(crate) min_output: f64,
    pub(crate) max_output: f64,
    pub(crate) anti_windup_enabled: bool,
    pub(crate) derivative_filter_time_constant: f64,
}

#[derive(Debug)]
pub(crate) struct Pid {
    settings: PidSettings,
    accumulated_error: f64,
    previous_temperature: f64,
    filtered_temperature_rate: f64,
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
    pub(crate) fn new(settings: PidSettings, initial_temperature: f64) -> Self {
        assert!(
            settings.derivative_filter_time_constant.is_finite()
                && settings.derivative_filter_time_constant >= 0.0,
            "derivative filter time constant must be finite and nonnegative"
        );

        Self {
            settings,
            accumulated_error: 0.0,
            previous_temperature: initial_temperature,
            filtered_temperature_rate: 0.0,
        }
    }

    pub(crate) fn update(&mut self, target: f64, measurement: f64, dt: f64) -> ControlOutput {
        assert!(dt.is_finite() && dt > 0.0, "dt must be finite and positive");

        let current_error = error(target, measurement);
        let derivative_command = self.derivative_command(measurement, dt);
        let proportional_command = self.settings.kp * current_error;
        let candidate_accumulated_error = self.accumulated_error + current_error * dt;

        let candidate_command = proportional_command
            + self.settings.ki * candidate_accumulated_error
            + derivative_command;

        if self.should_integrate(candidate_command, current_error) {
            self.accumulated_error = candidate_accumulated_error;
        }

        let integral_command = self.settings.ki * self.accumulated_error;
        let requested_command = proportional_command + integral_command + derivative_command;
        let applied_command =
            requested_command.clamp(self.settings.min_output, self.settings.max_output);

        self.previous_temperature = measurement;

        ControlOutput {
            proportional: proportional_command,
            integral: integral_command,
            derivative: derivative_command,
            requested: requested_command,
            applied: applied_command,
        }
    }

    fn derivative_command(&mut self, measurement: f64, dt: f64) -> f64 {
        let temperature_rate = (measurement - self.previous_temperature) / dt;

        if self.settings.derivative_filter_time_constant == 0.0 {
            self.filtered_temperature_rate = temperature_rate;
        } else {
            let response_fraction =
                1.0 - (-dt / self.settings.derivative_filter_time_constant).exp();

            self.filtered_temperature_rate +=
                (temperature_rate - self.filtered_temperature_rate) * response_fraction;
        }

        -self.settings.kd * self.filtered_temperature_rate
    }

    fn should_integrate(&self, candidate_command: f64, error: f64) -> bool {
        if !self.settings.anti_windup_enabled {
            return true;
        }

        let would_wind_up_high = candidate_command > self.settings.max_output && error > 0.0;
        let would_wind_up_low = candidate_command < self.settings.min_output && error < 0.0;

        !would_wind_up_high && !would_wind_up_low
    }
}

fn error(target: f64, current: f64) -> f64 {
    target - current
}
