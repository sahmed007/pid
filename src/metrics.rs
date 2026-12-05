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
