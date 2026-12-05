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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proportional_output_scales_with_error() {
        let settings = PidSettings {
            kp: 2.0,
            ki: 0.0,
            kd: 0.0,
            min_output: 0.0,
            max_output: 10.0,
            anti_windup_enabled: true,
            derivative_filter_time_constant: 0.0,
        };

        let mut controller = Pid::new(settings, 19.0);
        let output = controller.update(22.0, 19.0, 1.0);

        assert_eq!(output.proportional, 6.0);
        assert_eq!(output.integral, 0.0);
        assert_eq!(output.derivative, 0.0);
        assert_eq!(output.requested, 6.0);
        assert_eq!(output.applied, 6.0);
    }

    #[test]
    fn integral_output_accumulates_error_over_time() {
        let settings = PidSettings {
            kp: 0.0,
            ki: 2.0,
            kd: 0.0,
            min_output: 0.0,
            max_output: 100.0,
            anti_windup_enabled: true,
            derivative_filter_time_constant: 0.0,
        };

        let mut controller = Pid::new(settings, 19.0);
        let first = controller.update(22.0, 19.0, 0.5);
        let second = controller.update(22.0, 19.0, 1.0);

        assert_eq!(first.integral, 3.0);
        assert_eq!(second.integral, 9.0);
    }

    #[test]
    fn derivative_output_opposes_measurement_changes() {
        let settings = PidSettings {
            kp: 0.0,
            ki: 0.0,
            kd: 2.0,
            min_output: 0.0,
            max_output: 10.0,
            anti_windup_enabled: true,
            derivative_filter_time_constant: 0.0,
        };

        let mut controller = Pid::new(settings, 19.0);

        // a target change alone must not produce a derivative kick
        let steady = controller.update(22.0, 19.0, 1.0);
        let target_changed = controller.update(25.0, 19.0, 1.0);
        assert_eq!(steady.derivative, 0.0);
        assert_eq!(target_changed.derivative, 0.0);

        // rising 1°C in half a second gives D = -2 × (1 / 0.5)
        let warming = controller.update(25.0, 20.0, 0.5);
        assert_eq!(warming.derivative, -4.0);

        // use the previous measurement (20°C), not the initial temperature
        let cooling = controller.update(25.0, 18.0, 1.0);
        assert_eq!(cooling.derivative, 4.0);
    }

    #[test]
    fn applied_output_is_clamped_to_limits() {
        let settings = PidSettings {
            kp: 4.0,
            ki: 0.0,
            kd: 0.0,
            min_output: 0.0,
            max_output: 10.0,
            anti_windup_enabled: true,
            derivative_filter_time_constant: 0.0,
        };

        let mut controller = Pid::new(settings, 19.0);

        let above_max = controller.update(22.0, 19.0, 1.0);
        assert_eq!(above_max.requested, 12.0);
        assert_eq!(above_max.applied, 10.0);

        let below_min = controller.update(22.0, 25.0, 1.0);
        assert_eq!(below_min.requested, -12.0);
        assert_eq!(below_min.applied, 0.0);

        let within_limits = controller.update(22.0, 21.0, 1.0);
        assert_eq!(within_limits.requested, 4.0);
        assert_eq!(within_limits.applied, 4.0);
    }

    #[test]
    fn anti_windup_blocks_accumulation_but_allows_unwinding() {
        let settings = PidSettings {
            kp: 1.0,
            ki: 1.0,
            kd: 0.0,
            min_output: 0.0,
            max_output: 10.0,
            anti_windup_enabled: true,
            derivative_filter_time_constant: 0.0,
        };

        let mut controller = Pid::new(settings, 20.0);

        // build an integral contribution of 8 while reaching the upper limit
        let initial = controller.update(22.0, 20.0, 4.0);
        assert_eq!(initial.integral, 8.0);
        assert_eq!(initial.applied, 10.0);

        // repeated positive error must not accumulate farther into saturation
        for _ in 0..3 {
            let saturated = controller.update(22.0, 17.0, 1.0);
            assert_eq!(saturated.integral, 8.0);
            assert_eq!(saturated.requested, 13.0);
            assert_eq!(saturated.applied, 10.0);
        }

        // reversing the error must let the stored integral decrease
        let unwinding = controller.update(22.0, 23.0, 1.0);
        assert_eq!(unwinding.integral, 7.0);
        assert_eq!(unwinding.applied, 6.0);

        // also block accumulation beyond the lower limit
        let below_min = controller.update(22.0, 32.0, 1.0);
        assert_eq!(below_min.integral, 7.0);
        assert_eq!(below_min.requested, -3.0);
        assert_eq!(below_min.applied, 0.0);

        let recovered = controller.update(22.0, 21.0, 1.0);
        assert_eq!(recovered.integral, 8.0);
        assert_eq!(recovered.applied, 9.0);
    }

    #[test]
    fn derivative_filter_smooths_changes_and_zero_bypasses_it() {
        let settings = PidSettings {
            kp: 0.0,
            ki: 0.0,
            kd: 2.0,
            min_output: 0.0,
            max_output: 10.0,
            anti_windup_enabled: true,
            // This time constant gives the filter a one-second half-life.
            derivative_filter_time_constant: 1.0 / std::f64::consts::LN_2,
        };
        let mut filtered = Pid::new(settings.clone(), 19.0);
        let mut unfiltered = Pid::new(
            PidSettings {
                derivative_filter_time_constant: 0.0,
                ..settings
            },
            19.0,
        );

        let filtered_jump = filtered.update(22.0, 21.0, 1.0);
        let raw_jump = unfiltered.update(22.0, 21.0, 1.0);
        assert_eq!(raw_jump.derivative, -4.0);
        assert!((filtered_jump.derivative - (-2.0)).abs() < 1e-9);

        // With the measurement held steady, only the filtered signal has a tail.
        let filtered_steady = filtered.update(22.0, 21.0, 1.0);
        let raw_steady = unfiltered.update(22.0, 21.0, 1.0);
        assert_eq!(raw_steady.derivative, 0.0);
        assert!((filtered_steady.derivative - (-1.0)).abs() < 1e-9);

        let filtered_later = filtered.update(22.0, 21.0, 1.0);
        assert!((filtered_later.derivative - (-0.5)).abs() < 1e-9);
    }

    #[test]
    fn update_rejects_invalid_time_steps() {
        for dt in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let result = std::panic::catch_unwind(|| {
                let settings = PidSettings {
                    kp: 1.0,
                    ki: 1.0,
                    kd: 1.0,
                    min_output: 0.0,
                    max_output: 10.0,
                    anti_windup_enabled: true,
                    derivative_filter_time_constant: 0.0,
                };
                let mut controller = Pid::new(settings, 19.0);
                controller.update(22.0, 19.0, dt);
            });

            assert!(result.is_err(), "expected dt={dt:?} to be rejected");
        }
    }
}
