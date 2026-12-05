use crate::pid::{ControlOutput, Pid, PidSettings};
use rand::{RngExt, SeedableRng, rngs::StdRng};

const TARGET_TEMPERATURE: f64 = 22.0;
const INITIAL_TEMPERATURE: f64 = 19.0;
const TIME_STEP_SECONDS: f64 = 1.0;

const HEATING_RATE_PER_COMMAND_UNIT: f64 = 0.1;
const OUTDOOR_TEMPERATURE: f64 = 12.0;
const HEAT_LOSS_COEFFICIENT: f64 = 0.02;

pub(crate) const MIN_COMMAND: f64 = 0.0;
pub(crate) const MAX_COMMAND: f64 = 10.0;

#[derive(Debug, Clone)]
pub(crate) struct Sample {
    pub(crate) time: f64,
    pub(crate) target: f64,
    pub(crate) temperature: f64,
    pub(crate) output: ControlOutput,
    pub(crate) desired_warming_rate: f64,
    pub(crate) actual_warming_rate: f64,
    pub(crate) measured_temperature: f64,
}

pub(crate) struct Disturbance {
    pub(crate) starts_at: f64,
    pub(crate) outdoor_temperature: f64,
}

pub(crate) struct SimulationSettings {
    pub(crate) kp: f64,
    pub(crate) ki: f64,
    pub(crate) kd: f64,
    pub(crate) disturbance: Disturbance,
    pub(crate) heater_time_constant: f64,
    pub(crate) anti_windup_enabled: bool,
    pub(crate) sensor_noise_amplitude: f64,
    pub(crate) derivative_filter_time_constant: f64,
    pub(crate) sample_count: usize,
}

impl Default for SimulationSettings {
    fn default() -> Self {
        Self {
            kp: 4.0,
            ki: 2.0,
            kd: 1.0,
            disturbance: Disturbance {
                starts_at: 100.0,
                outdoor_temperature: 2.0,
            },
            heater_time_constant: 5.0,
            anti_windup_enabled: true,
            sensor_noise_amplitude: 0.1,
            derivative_filter_time_constant: 0.0,
            sample_count: 200,
        }
    }
}

pub(crate) fn simulate(settings: &SimulationSettings) -> Vec<Sample> {
    assert!(
        settings.sensor_noise_amplitude.is_finite() && settings.sensor_noise_amplitude >= 0.0,
        "sensor noise amplitude must be finite and nonnegative"
    );
    assert!(
        settings.heater_time_constant.is_finite() && settings.heater_time_constant > 0.0,
        "heater time constant must be finite and positive"
    );
    assert!(settings.sample_count > 0, "sample count must be positive");

    let target_temp = TARGET_TEMPERATURE;
    let mut current_temp = INITIAL_TEMPERATURE;
    let dt = TIME_STEP_SECONDS;

    let mut actual_warming_rate = 0.0;
    let response_fraction = 1.0 - (-dt / settings.heater_time_constant).exp();

    let pid_settings = PidSettings {
        kp: settings.kp,
        ki: settings.ki,
        kd: settings.kd,
        min_output: MIN_COMMAND,
        max_output: MAX_COMMAND,
        anti_windup_enabled: settings.anti_windup_enabled,
        derivative_filter_time_constant: settings.derivative_filter_time_constant,
    };

    let mut controller = Pid::new(pid_settings, current_temp);

    let mut samples: Vec<Sample> = Vec::with_capacity(settings.sample_count);
    let mut rng = StdRng::seed_from_u64(42);

    for t in 1..=settings.sample_count {
        let time = (t - 1) as f64 * dt;

        let outdoor_temperature = if time >= settings.disturbance.starts_at {
            settings.disturbance.outdoor_temperature
        } else {
            OUTDOOR_TEMPERATURE
        };

        let heat_loss_rate = HEAT_LOSS_COEFFICIENT * (current_temp - outdoor_temperature);
        let noise = rng.random_range(-1.0..=1.0) * settings.sensor_noise_amplitude;
        let measured_temperature = current_temp + noise;

        let output = controller.update(target_temp, measured_temperature, dt);

        let desired_warming_rate = output.applied * HEATING_RATE_PER_COMMAND_UNIT;
        let sampled_warming_rate = actual_warming_rate;
        actual_warming_rate += (desired_warming_rate - actual_warming_rate) * response_fraction;

        let step_temp = step_temperature(current_temp, actual_warming_rate, heat_loss_rate, dt);

        samples.push(Sample {
            time,
            target: target_temp,
            temperature: current_temp,
            measured_temperature,
            output,
            actual_warming_rate: sampled_warming_rate,
            desired_warming_rate,
        });

        current_temp = step_temp;
    }

    samples
}

fn step_temperature(current: f64, warming_rate: f64, heat_loss_rate: f64, dt: f64) -> f64 {
    current + (warming_rate - heat_loss_rate) * dt
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_noise_matches_actual_temperature() {
        let settings = SimulationSettings {
            sensor_noise_amplitude: 0.0,
            sample_count: 20,
            ..SimulationSettings::default()
        };

        let samples = simulate(&settings);
        assert_eq!(samples.len(), settings.sample_count);
        for sample in samples {
            assert_eq!(sample.measured_temperature, sample.temperature);
        }
    }

    #[test]
    fn identical_settings_produce_identical_samples() {
        let settings = SimulationSettings {
            sensor_noise_amplitude: 0.5,
            sample_count: 20,
            ..SimulationSettings::default()
        };

        let first = simulate(&settings);
        let second = simulate(&settings);
        assert_eq!(first.len(), settings.sample_count);
        assert_eq!(second.len(), first.len());
        assert!(
            first
                .iter()
                .any(|s| s.measured_temperature != s.temperature)
        );

        for (a, b) in first.iter().zip(&second) {
            assert_eq!(a.time, b.time);
            assert_eq!(a.target, b.target);
            assert_eq!(a.temperature, b.temperature);
            assert_eq!(a.measured_temperature, b.measured_temperature);
            assert_eq!(a.desired_warming_rate, b.desired_warming_rate);
            assert_eq!(a.actual_warming_rate, b.actual_warming_rate);
            assert_eq!(a.output.proportional, b.output.proportional);
            assert_eq!(a.output.integral, b.output.integral);
            assert_eq!(a.output.derivative, b.output.derivative);
            assert_eq!(a.output.requested, b.output.requested);
            assert_eq!(a.output.applied, b.output.applied);
        }
    }

    #[test]
    fn disturbance_changes_temperature_after_start_time() {
        let mut settings = SimulationSettings {
            sensor_noise_amplitude: 0.0,
            sample_count: 20,
            disturbance: Disturbance {
                starts_at: 5.0 * TIME_STEP_SECONDS,
                outdoor_temperature: OUTDOOR_TEMPERATURE,
            },
            ..SimulationSettings::default()
        };

        let baseline = simulate(&settings);
        settings.disturbance.outdoor_temperature = OUTDOOR_TEMPERATURE - 10.0;
        let disturbed = simulate(&settings);

        assert_eq!(baseline.len(), settings.sample_count);
        assert_eq!(disturbed.len(), baseline.len());

        for (normal, colder) in baseline.iter().zip(&disturbed).take(6) {
            assert_eq!(normal.temperature, colder.temperature);
            assert_eq!(normal.output.applied, colder.output.applied);
        }

        assert!(disturbed[6].temperature < baseline[6].temperature);
    }
}
