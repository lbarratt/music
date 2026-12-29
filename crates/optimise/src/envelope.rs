//! Fit the values of a stepped lane. The caller owns its event times and units.
use crate::{Axis, Outcome, Search};
use serde::{Deserialize, Serialize};
use std::io;

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Envelope {
    pub min: f64,
    pub max: f64,
    /// One budget per model, including its starting point.
    pub search: Search,
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Model {
    Constant,
    Shift,
    Independent,
}

#[derive(Serialize)]
pub struct Fit {
    pub constant: Outcome,
    pub shift: Outcome,
    pub independent: Outcome,
}

impl Envelope {
    fn axis(&self, initial: f64) -> Axis {
        Axis {
            initial,
            min: self.min,
            max: self.max,
            steps: 0,
        }
    }

    /// The first value is the preroll control, followed by one value per event.
    /// A rigid translation is bounded so it can never clip the contour.
    fn shift_axis(&self, seed: &[f64]) -> io::Result<Axis> {
        if seed.len() < 2 {
            return Err(io::Error::other(
                "Expected an initial value and at least one event",
            ));
        }

        let mut low = self.max;
        let mut high = self.min;

        for &value in seed {
            self.axis(value).validate()?;

            low = low.min(value);
            high = high.max(value);
        }

        Ok(Axis {
            min: self.min,
            max: low + (self.max - high),
            initial: low,
            steps: 0,
        })
    }

    pub fn validate(&self, seed: &[f64]) -> io::Result<()> {
        self.shift_axis(seed)?;
        self.search.validate(&[self.axis(seed[0])])
    }

    /// Evaluate the exact recording first. Trial values always describe the
    /// decoded lane, even when the internal search has a single coordinate.
    pub fn fit(
        &self,
        seed: &[f64],
        mut evaluate: impl FnMut(Model, usize, &[f64]) -> io::Result<f64>,
    ) -> io::Result<Fit> {
        self.validate(seed)?;

        let axis = self.shift_axis(seed)?;
        let translate = |position: f64| {
            let offset = position - axis.initial;

            seed.iter()
                .map(|x| (x + offset).clamp(self.min, self.max))
                .collect::<Vec<_>>()
        };

        // A full-span recording already touches both bounds.
        let shift = if axis.min == axis.max {
            Outcome {
                evaluations: 1,
                best: 0,
                loss: evaluate(Model::Shift, 0, seed)?,
                values: seed.to_vec(),
                winners: Vec::new(),
            }
        } else {
            let mut result = self
                .search
                .minimise(&[axis], |i, x| evaluate(Model::Shift, i, &translate(x[0])))?;

            result.values = translate(result.values[0]);

            result
        };

        if !shift.loss.is_finite() {
            return Err(io::Error::other("Non-finite envelope loss"));
        }

        let constant = self.search.minimise(&[self.axis(seed[0])], |i, x| {
            evaluate(Model::Constant, i, x)
        })?;

        let axes = shift
            .values
            .iter()
            .map(|&v| self.axis(v))
            .collect::<Vec<_>>();

        let independent = self
            .search
            .minimise(&axes, |i, x| evaluate(Model::Independent, i, x))?;

        Ok(Fit {
            constant,
            shift,
            independent,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENV: Envelope = Envelope {
        min: 0.0,
        max: 1.0,
        search: Search {
            budget: 90,
            rounds: 5,
            initial_step: 0.5,
        },
    };

    #[test]
    fn preserves_offsets_then_frees_each_knot() {
        let seed = [0.5, 0.25, 0.75];
        let goal = [0.75, 0.625, 0.875];

        let fit = ENV
            .fit(&seed, |model, i, values| {
                if model == Model::Shift {
                    if i == 0 {
                        assert_eq!(values, seed);
                    }

                    assert_eq!(values[0] - values[1], 0.25);
                    assert_eq!(values[2] - values[0], 0.25);
                }

                Ok(goal
                    .iter()
                    .zip(values.iter().cycle())
                    .map(|(a, b)| (a - b).powi(2))
                    .sum())
            })
            .unwrap();

        assert_eq!(fit.constant.values, [0.75]);
        assert_eq!(fit.independent.values, goal);
        assert_eq!(fit.independent.loss, 0.0);
    }

    #[test]
    fn full_span_has_no_rigid_movement_and_invalid_seeds_never_render() {
        let fit = ENV.fit(&[0., 1.], |_, _, _| Ok(1.)).unwrap();

        assert_eq!(fit.shift.evaluations, 1);
        assert_eq!(fit.independent.values, [0., 1.]);

        for seed in [&[][..], &[0.1], &[0.5, f64::NAN], &[0.5, 1.2]] {
            assert!(ENV.fit(seed, |_, _, _| panic!()).is_err());
        }
    }
}
