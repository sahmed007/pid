use crate::pid::{ControlOutput, Pid};
use rand::{RngExt, SeedableRng, rngs::StdRng};

const TARGET_TEMPERATURE: f64 = 22.0;
const INITIAL_TEMPERATURE: f64 = 19.0;
const TIME_STEP_SECONDS: f64 = 1.0;

const HEATING_RATE_PER_COMMAND_UNIT: f64 = 0.1;
const OUTDOOR_TEMPERATURE: f64 = 12.0;
const HEAT_LOSS_COEFFICIENT: f64 = 0.02;

const MIN_COMMAND: f64 = 0.0;
const MAX_COMMAND: f64 = 10.0;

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

pub(crate) fn simulate(
    kp: f64,
    ki: f64,
    kd: f64,
    disturbance: &Disturbance,
    heater_time_constant: f64,
    anti_windup_enabled: bool,
    sensor_noise_amplitude: f64,
    derivative_filter_time_constant: f64,
    sample_count: usize,
) -> Vec<Sample> {
    assert!(
        sensor_noise_amplitude.is_finite() && sensor_noise_amplitude >= 0.0,
        "sensor noise amplitude must be finite and nonnegative"
    );
    assert!(
        heater_time_constant.is_finite() && heater_time_constant > 0.0,
        "heater time constant must be finite and positive"
    );
    assert!(sample_count > 0, "sample count must be positive");

    let target_temp = TARGET_TEMPERATURE;
    let mut current_temp = INITIAL_TEMPERATURE;
    let dt = TIME_STEP_SECONDS;

    let mut actual_warming_rate = 0.0;
    let response_fraction = 1.0 - (-dt / heater_time_constant).exp();

    let mut controller = Pid::new(
        kp,
        ki,
        kd,
        MIN_COMMAND,
        MAX_COMMAND,
        current_temp,
        anti_windup_enabled,
        derivative_filter_time_constant,
    );

    let mut samples: Vec<Sample> = Vec::with_capacity(sample_count);
    let mut rng = StdRng::seed_from_u64(42);

    for t in 1..=sample_count {
        let time = (t - 1) as f64 * dt;

        let outdoor_temperature = if time >= disturbance.starts_at {
            disturbance.outdoor_temperature
        } else {
            OUTDOOR_TEMPERATURE
        };

        let heat_loss_rate = HEAT_LOSS_COEFFICIENT * (current_temp - outdoor_temperature);
        let noise = rng.random_range(-1.0..=1.0) * sensor_noise_amplitude;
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
