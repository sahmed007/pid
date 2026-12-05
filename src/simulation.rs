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
