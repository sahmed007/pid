use crate::simulation::Sample;

pub(crate) struct Performance {
    pub(crate) max_overshoot: f64,
    pub(crate) mean_absolute_error: f64,
}

pub(crate) fn calculate(samples: &[Sample]) -> Option<Performance> {
    if samples.is_empty() {
        return None;
    }

    let mut max_overshoot: f64 = 0.0;
    let mut total_absolute_error = 0.0;

    for sample in samples {
        let difference = sample.temperature - sample.target;
        max_overshoot = max_overshoot.max(difference);
        total_absolute_error += difference.abs();
    }

    Some(Performance {
        max_overshoot,
        mean_absolute_error: total_absolute_error / samples.len() as f64,
    })
}
