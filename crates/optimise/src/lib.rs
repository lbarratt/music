//! Deterministic, bounded search for an expensive scalar objective.
//! The callback owns evaluation and logging. No audio or host dependencies.
pub mod envelope;

use serde::{Deserialize, Serialize};
use std::{collections::HashSet, io};

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Axis {
    pub initial: f64,
    pub min: f64,
    pub max: f64,
    /// Number of intervals on the full 0..=1 control. Zero means continuous.
    pub steps: u32,
}

impl Axis {
    fn validate(&self) -> io::Result<()> {
        if !(0.0..=1.0).contains(&self.min)
            || !(0.0..=1.0).contains(&self.max)
            || self.min >= self.max
            || !(self.min..=self.max).contains(&self.initial)
        {
            return Err(io::Error::other(
                "Expected min <= initial <= max and min < max within [0, 1]",
            ));
        }

        if self.steps != 0 {
            let n = f64::from(self.steps);

            if (self.initial - (self.initial * n).round() / n).abs() > 1e-8
                || (self.min * n).ceil() >= (self.max * n).floor()
            {
                return Err(io::Error::other(
                    "Stepped range needs an aligned start and at least two valid values",
                ));
            }
        }

        Ok(())
    }

    fn offset(self, from: f64, fraction: f64) -> f64 {
        let delta = fraction * (self.max - self.min);

        if self.steps == 0 {
            return (from + delta).clamp(self.min, self.max);
        }

        let n = f64::from(self.steps);
        let jump = (delta.abs() * n).round().max(1.0).copysign(delta);
        let index =
            ((from * n).round() + jump).clamp((self.min * n).ceil(), (self.max * n).floor());

        index / n
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Search {
    /// Includes the initial evaluation. Rounds can finish early at this cap.
    pub budget: usize,
    pub rounds: u32,
    /// Fraction of each axis range. Halve the radius after every round.
    pub initial_step: f64,
}

#[derive(Debug, Serialize)]
pub struct Outcome {
    pub evaluations: usize,
    pub best: usize,
    pub loss: f64,
    pub values: Vec<f64>,
    /// Incumbent trial indices after each round, including a partial last round.
    pub winners: Vec<usize>,
}

impl Search {
    pub fn validate(&self, axes: &[Axis]) -> io::Result<()> {
        if axes.is_empty()
            || self.budget < 2
            || !(1..=52).contains(&self.rounds)
            || !(0.0..=1.0).contains(&self.initial_step)
            || self.initial_step == 0.0
        {
            return Err(io::Error::other(
                "Expected axes, budget >= 2, 1..=52 rounds and initial_step in (0, 1]",
            ));
        }

        for axis in axes {
            axis.validate()?;
        }

        Ok(())
    }

    /// Compare both neighbours of the same centre, then advance to the next
    /// coordinate. Ties keep the earlier trial. Never re-evaluate a point.
    pub fn minimise(
        &self,
        axes: &[Axis],
        mut evaluate: impl FnMut(usize, &[f64]) -> io::Result<f64>,
    ) -> io::Result<Outcome> {
        self.validate(axes)?;

        let key = |x: &[f64]| x.iter().map(|v| v.to_bits()).collect::<Vec<_>>();

        let mut score = |index, x: &[f64]| {
            let loss = evaluate(index, x)?;

            if !loss.is_finite() {
                return Err(io::Error::other("Objective returned a non-finite loss"));
            }

            Ok(loss)
        };

        let start: Vec<_> = axes.iter().map(|a| a.initial).collect();
        let mut seen = HashSet::from([key(&start)]);

        let mut result = Outcome {
            evaluations: 1,
            best: 0,
            loss: score(0, &start)?,
            values: start,
            winners: Vec::new(),
        };

        let mut step = self.initial_step;

        for _ in 0..self.rounds {
            'round: for (i, axis) in axes.iter().enumerate() {
                let centre = result.values[i];

                for delta in [-step, step] {
                    if result.evaluations == self.budget {
                        break 'round;
                    }

                    let mut point = result.values.clone();
                    point[i] = axis.offset(centre, delta);

                    if !seen.insert(key(&point)) {
                        continue;
                    }

                    let loss = score(result.evaluations, &point)?;

                    if loss < result.loss {
                        result.best = result.evaluations;
                        result.loss = loss;
                        result.values = point;
                    }

                    result.evaluations += 1;
                }
            }

            result.winners.push(result.best);

            if result.evaluations == self.budget {
                break;
            }

            step *= 0.5;
        }

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEARCH: Search = Search {
        budget: 50,
        rounds: 5,
        initial_step: 0.25,
    };

    const AXIS: Axis = Axis {
        initial: 0.5,
        min: 0.0,
        max: 1.0,
        steps: 0,
    };

    #[test]
    fn finds_minimum_in_both_directions_and_repeats_exactly() {
        let run = || {
            let mut trace = Vec::new();

            let outcome = SEARCH
                .minimise(&[AXIS, AXIS], |i, p| {
                    assert_eq!(i, trace.len());
                    assert!(!trace.contains(&p.to_vec()));

                    trace.push(p.to_vec());

                    Ok((p[0] - 0.125).powi(2) + (p[1] - 0.8125).powi(2))
                })
                .unwrap();

            assert_eq!(outcome.loss, 0.0);
            assert_eq!(outcome.values, trace[outcome.best]);
            assert_eq!(outcome.evaluations, trace.len());
            assert_eq!(outcome.winners.len(), 5);

            trace
        };

        assert_eq!(run(), run());
    }

    #[test]
    fn budget_counts_initial_point_and_ties_do_not_move() {
        let search = Search {
            budget: 3,
            ..SEARCH
        };

        let result = search.minimise(&[AXIS, AXIS], |_, _| Ok(2.0)).unwrap();

        assert_eq!(result.best, 0);
        assert_eq!(result.evaluations, 3);
        assert_eq!(result.values, [0.5, 0.5]);
    }

    #[test]
    fn respects_non_grid_bounds_and_skips_repeated_steps() {
        let axis = Axis {
            steps: 4,
            min: 0.1,
            max: 0.9,
            ..AXIS
        };
        let mut seen = Vec::new();

        let result = SEARCH
            .minimise(&[axis], |_, x| {
                seen.push(x[0]);

                Ok(x[0])
            })
            .unwrap();

        assert_eq!(seen, [0.5, 0.25, 0.75]);
        assert_eq!(result.values, [0.25]);
    }

    #[test]
    fn rejects_invalid_domains_objectives_and_limits() {
        for axis in [
            Axis {
                min: f64::NAN,
                ..AXIS
            },
            Axis { max: 0.4, ..AXIS },
            Axis {
                initial: 0.6,
                steps: 4,
                ..AXIS
            },
            Axis {
                min: 0.4,
                max: 0.6,
                steps: 2,
                ..AXIS
            },
        ] {
            assert!(SEARCH.validate(&[axis]).is_err());
        }

        assert!(SEARCH.validate(&[]).is_err());
        assert!(
            Search {
                budget: 1,
                ..SEARCH
            }
            .validate(&[AXIS])
            .is_err()
        );
        assert!(
            Search {
                initial_step: 0.0,
                ..SEARCH
            }
            .validate(&[AXIS])
            .is_err()
        );
        assert!(SEARCH.minimise(&[AXIS], |_, _| Ok(f64::NAN)).is_err());
        assert!(
            SEARCH
                .minimise(&[AXIS], |_, _| Err(io::Error::other("failure")))
                .is_err()
        );
    }
}
