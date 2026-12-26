//! Refine a scalar grid using the measured parameter values and their losses.

#[derive(Debug, Clone, Copy)]
pub struct Observation {
    pub value: f64,
    pub loss: f64,
}

#[derive(Debug, PartialEq)]
pub struct Refinement {
    /// Index into the original observations. Equal losses keep the first take.
    pub best: usize,
    /// Midpoints on either side of the winner, in increasing order.
    pub targets: Vec<f64>,
}

/// Pass the accumulated observations each round. At either boundary only
/// refine toward the sampled range. Skip duplicate or unrepresentable steps.
pub fn refine(trials: &[Observation]) -> Result<Refinement, &'static str> {
    if trials.is_empty() {
        return Err("Expected at least one observation");
    }

    let mut best = 0;

    for (index, trial) in trials.iter().enumerate() {
        if !trial.value.is_finite() || !trial.loss.is_finite() {
            return Err("Expected finite parameter values and losses");
        }

        if trial.loss < trials[best].loss {
            best = index;
        }
    }

    let center = trials[best].value;
    let mut lower = f64::NEG_INFINITY;
    let mut upper = f64::INFINITY;

    for trial in trials {
        if trial.value < center {
            lower = lower.max(trial.value);
        } else if trial.value > center {
            upper = upper.min(trial.value);
        }
    }

    let targets = [lower, upper]
        .into_iter()
        .filter(|value| value.is_finite())
        .map(|value| center.midpoint(value))
        .filter(|&value| value > lower && value < upper && value != center)
        .collect();

    Ok(Refinement { best, targets })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(value: f64, loss: f64) -> Observation {
        Observation { value, loss }
    }

    #[test]
    fn bisects_only_the_nearest_distinct_neighbours_and_keeps_the_first_tie() {
        let trials = [
            sample(1.0, 3.0),
            sample(0.5, 1.0),
            sample(0.0, 1.0),
            sample(0.5, 2.0),
            sample(0.75, 2.0),
        ];

        assert_eq!(
            refine(&trials).unwrap(),
            Refinement {
                best: 1,
                targets: vec![0.25, 0.625],
            }
        );

        assert_eq!(refine(&trials[..2]).unwrap().targets, vec![0.75]);
        assert_eq!(refine(&trials[1..3]).unwrap().targets, vec![0.25]);
    }

    #[test]
    fn terminates_when_no_new_targets_are_representable() {
        let trials = [sample(1.0, 0.0), sample(1.0_f64.next_up(), 2.0)];

        assert!(refine(&trials).unwrap().targets.is_empty());
        assert!(refine(&trials[..1]).unwrap().targets.is_empty());
    }

    #[test]
    fn rejects_empty_or_nonfinite_trials() {
        assert!(refine(&[]).is_err());
        assert!(refine(&[sample(1.0, f64::NAN)]).is_err());
        assert!(refine(&[sample(f64::INFINITY, 1.0)]).is_err());
    }
}
