fn main() {
    let mut target_temp = 22.0;
    let mut current_temp = 19.0;
    let kp = 4.0;
    let ki = 2.0;
    let kd = 1.0;
    let dt = 1.0;

    let mut accumulated_error = 0.0;
    let mut previous_temp = current_temp;
    let heat_loss_rate = 0.2;

    for t in 1..=200 {
        if t == 100 {
            target_temp = 23.0;
        }

        let current_error = error(target_temp, current_temp);
        let temperature_rate = (current_temp - previous_temp) / dt;

        let derivative_command = -kd * temperature_rate;
        let proportional_command = proportional(target_temp, current_temp, kp);

        let candidate_accumulated_error = accumulated_error + current_error * dt;

        let candidate_command =
            proportional_command + ki * candidate_accumulated_error + derivative_command;

        let pushes_above_max = candidate_command > 10.0 && current_error > 0.0;
        let pushes_below_min = candidate_command < 0.0 && current_error < 0.0;

        if !(pushes_above_max || pushes_below_min) {
            accumulated_error = candidate_accumulated_error;
        }

        let integral_command = ki * accumulated_error;
        let requested_command = proportional_command + integral_command + derivative_command;
        let applied_command = requested_command.clamp(0.0, 10.0);
        let step_temp = step_temperature(current_temp, applied_command, heat_loss_rate, dt);

        println!(
            "Step: {}, Current Temp: {}, Requested Command: {}, Applied Command: {}, Accumulated Error: {}, Temp Rate: {}",
            t, step_temp, requested_command, applied_command, accumulated_error, temperature_rate
        );

        previous_temp = current_temp;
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
