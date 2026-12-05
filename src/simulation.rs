use crate::pid::{ControlOutput, Pid};

const TARGET_TEMPERATURE: f64 = 22.0;
const INITIAL_TEMPERATURE: f64 = 19.0;
const TIME_STEP_SECONDS: f64 = 1.0;
const SIMULATION_STEPS: usize = 200;

const BASE_HEAT_LOSS_RATE: f64 = 0.2;
const HEATING_RATE_PER_COMMAND_UNIT: f64 = 0.1;

const MIN_COMMAND: f64 = 0.0;
const MAX_COMMAND: f64 = 10.0;

#[derive(Debug)]
pub(crate) struct Sample {
    pub(crate) time: f64,
    pub(crate) target: f64,
    pub(crate) temperature: f64,
    pub(crate) output: ControlOutput,
    pub(crate) desired_warming_rate: f64,
    pub(crate) actual_warming_rate: f64,
}

pub(crate) struct Disturbance {
    pub(crate) starts_at: f64,
    pub(crate) heat_loss_rate: f64,
}

pub(crate) fn simulate(
    kp: f64,
    ki: f64,
    kd: f64,
    disturbance: &Disturbance,
    heater_time_constant: f64,
    anti_windup_enabled: bool,
) -> Vec<Sample> {
    assert!(
        heater_time_constant.is_finite() && heater_time_constant > 0.0,
        "heater time constant must be finite and positive"
    );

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
    );
    let mut samples: Vec<Sample> = Vec::new();

    for t in 1..=SIMULATION_STEPS {
        let time = (t - 1) as f64 * dt;

        let heat_loss_rate = if time >= disturbance.starts_at {
            disturbance.heat_loss_rate
        } else {
            BASE_HEAT_LOSS_RATE
        };

        let output = controller.update(target_temp, current_temp, dt);

        let desired_warming_rate = output.applied * HEATING_RATE_PER_COMMAND_UNIT;
        let sampled_warming_rate = actual_warming_rate;
        actual_warming_rate += (desired_warming_rate - actual_warming_rate) * response_fraction;

        let step_temp = step_temperature(current_temp, actual_warming_rate, heat_loss_rate, dt);

        samples.push(Sample {
            time,
            target: target_temp,
            temperature: current_temp,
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
