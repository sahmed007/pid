use crate::pid::{ControlOutput, Pid};

#[derive(Debug)]
pub(crate) struct Sample {
    pub(crate) time: f64,
    pub(crate) target: f64,
    pub(crate) temperature: f64,
    pub(crate) output: ControlOutput,
}

pub(crate) fn simulate(kp: f64, ki: f64, kd: f64) -> Vec<Sample> {
    let mut target_temp = 22.0;
    let mut current_temp = 19.0;
    let dt = 1.0;
    let heat_loss_rate = 0.2;

    let mut controller = Pid::new(kp, ki, kd, 0.0, 10.0, current_temp);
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

fn step_temperature(current: f64, command: f64, heat_loss_rate: f64, dt: f64) -> f64 {
    let heating_rate_per_unit = 0.1; // °C per second per command unit
    let warming_rate = command * heating_rate_per_unit;
    current + (warming_rate - heat_loss_rate) * dt
}
