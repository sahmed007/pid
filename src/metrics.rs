use crate::simulation::{MAX_COMMAND, MIN_COMMAND, Sample};

pub(crate) struct Performance {
    pub(crate) max_overshoot: f64,
    pub(crate) mean_absolute_error: f64,
    pub(crate) final_absolute_error: f64,
    pub(crate) output_limit_percentage: f64,
}

pub(crate) fn calculate(samples: &[Sample]) -> Option<Performance> {
    let last_sample = samples.last()?;
    let mut samples_at_limit = 0;

    let mut max_overshoot: f64 = 0.0;
    let mut total_absolute_error = 0.0;

    for sample in samples {
        let difference = sample.temperature - sample.target;
        max_overshoot = max_overshoot.max(difference);
        total_absolute_error += difference.abs();

        if sample.output.applied == MIN_COMMAND || sample.output.applied == MAX_COMMAND {
            samples_at_limit += 1;
        }
    }

    Some(Performance {
        max_overshoot,
        mean_absolute_error: total_absolute_error / samples.len() as f64,
        final_absolute_error: (last_sample.target - last_sample.temperature).abs(),
        output_limit_percentage: samples_at_limit as f64 / samples.len() as f64 * 100.0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pid::ControlOutput;

    #[test]
    fn empty_samples_return_none() {
        let result = calculate(&[]);
        assert!(result.is_none());
    }

    #[test]
    fn all_temperatures_at_target_have_zero_error() {
        let sample = Sample {
            time: 0.0,
            target: 22.0,
            temperature: 22.0,
            measured_temperature: 22.0,
            output: ControlOutput {
                proportional: 0.0,
                integral: 2.0,
                derivative: 0.0,
                requested: 2.0,
                applied: 2.0,
            },
            desired_warming_rate: 0.2,
            actual_warming_rate: 0.2,
        };

        let samples = [
            sample.clone(),
            Sample {
                time: 1.0,
                ..sample.clone()
            },
            Sample {
                time: 2.0,
                ..sample.clone()
            },
        ];

        let performance =
            calculate(&samples).expect("nonempty samples should produce performance metrics");

        assert_eq!(performance.max_overshoot, 0.0);
        assert_eq!(performance.mean_absolute_error, 0.0);
        assert_eq!(performance.final_absolute_error, 0.0);
    }

    #[test]
    fn temperatures_below_target_have_zero_max_overshoot() {
        let sample = Sample {
            time: 0.0,
            target: 22.0,
            temperature: 21.0,
            measured_temperature: 22.0,
            output: ControlOutput {
                proportional: 0.0,
                integral: 2.0,
                derivative: 0.0,
                requested: 2.0,
                applied: 2.0,
            },
            desired_warming_rate: 0.2,
            actual_warming_rate: 0.2,
        };

        let samples = [
            sample.clone(),
            Sample {
                time: 1.0,
                temperature: 19.0,
                ..sample.clone()
            },
            Sample {
                time: 2.0,
                temperature: 20.0,
                ..sample.clone()
            },
        ];

        let performance =
            calculate(&samples).expect("nonempty samples should produce performance metrics");

        assert_eq!(performance.max_overshoot, 0.0);
    }

    #[test]
    fn single_sample_results_in_calculation() {
        let samples = [Sample {
            time: 0.0,
            target: 22.0,
            temperature: 25.0,
            measured_temperature: 22.0,
            output: ControlOutput {
                proportional: 0.0,
                integral: 2.0,
                derivative: 0.0,
                requested: 2.0,
                applied: 2.0,
            },
            desired_warming_rate: 0.2,
            actual_warming_rate: 0.2,
        }];

        let performance =
            calculate(&samples).expect("nonempty samples should produce performance metrics");

        assert_eq!(performance.final_absolute_error, 3.0);
        assert_eq!(performance.max_overshoot, 3.0);
        assert_eq!(performance.mean_absolute_error, 3.0);
        assert_eq!(performance.output_limit_percentage, 0.0);
    }

    #[test]
    fn output_limit_percentages_uses_applied_command() {
        let sample = Sample {
            time: 0.0,
            target: 22.0,
            temperature: 22.0,
            measured_temperature: 22.0,
            output: ControlOutput {
                proportional: 0.0,
                integral: 2.0,
                derivative: 0.0,
                requested: MAX_COMMAND + 5.0,
                applied: MAX_COMMAND,
            },
            desired_warming_rate: 0.2,
            actual_warming_rate: 0.2,
        };

        let samples = [
            sample.clone(),
            Sample {
                time: 1.0,
                output: ControlOutput {
                    requested: 5.0,
                    applied: 5.0,
                    ..sample.output.clone()
                },
                ..sample.clone()
            },
        ];

        let performance =
            calculate(&samples).expect("nonempty samples should produce performance metrics");

        assert_eq!(performance.output_limit_percentage, 50.0);
    }

    #[test]
    fn temperature_metrics_use_actual_temperature_not_sensor_reading() {
        let samples = [Sample {
            time: 0.0,
            target: 22.0,
            temperature: 22.0,
            measured_temperature: 25.0,
            output: ControlOutput {
                proportional: 0.0,
                integral: 2.0,
                derivative: 0.0,
                requested: 2.0,
                applied: 2.0,
            },
            desired_warming_rate: 0.2,
            actual_warming_rate: 0.2,
        }];

        let performance =
            calculate(&samples).expect("nonempty samples should produce performance metrics");

        assert_eq!(performance.max_overshoot, 0.0);
        assert_eq!(performance.mean_absolute_error, 0.0);
        assert_eq!(performance.final_absolute_error, 0.0);
    }

    #[test]
    fn mixed_temperatures_produce_correct_error_metrics() {
        let sample = Sample {
            time: 0.0,
            target: 22.0,
            temperature: 22.0,
            measured_temperature: 22.0,
            output: ControlOutput {
                proportional: 0.0,
                integral: 2.0,
                derivative: 0.0,
                requested: MAX_COMMAND + 5.0,
                applied: MAX_COMMAND,
            },
            desired_warming_rate: 0.2,
            actual_warming_rate: 0.2,
        };

        let samples = [
            Sample {
                time: 1.0,
                temperature: 20.0,
                ..sample.clone()
            },
            Sample {
                time: 2.0,
                temperature: 25.0,
                ..sample.clone()
            },
            Sample {
                time: 3.0,
                temperature: 21.0,
                ..sample.clone()
            },
        ];

        let performance =
            calculate(&samples).expect("nonempty samples should produce performance metrics");

        assert_eq!(performance.max_overshoot, 3.0);
        assert_eq!(performance.mean_absolute_error, 2.0);
        assert_eq!(performance.final_absolute_error, 1.0);
    }
}
