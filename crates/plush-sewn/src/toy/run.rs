use plushspec::PlushRigPose;

use super::gait::{LONGER, RUNS, Tread};
use super::walk::{Stride, cycle, footfalls};
use plush_loom::Mark;

impl Stride {
    /// The distance of one running step.
    #[must_use]
    pub fn leap(&self) -> f32 {
        self.step * LONGER
    }

    /// Where path distance `distance` falls in the cycle of two running steps, in [0, 1).
    #[must_use]
    pub fn run_fraction(&self, distance: f32) -> f32 {
        cycle(distance, self.leap())
    }

    /// The footfalls of a run as fractions of [`Stride::run_fraction`].
    #[must_use]
    pub const fn run_marks() -> [Mark; 2] {
        footfalls([1.0 - RUNS, 0.5 - RUNS])
    }

    /// The run over `base` after `distance`; `amount` blends it in from 0 to 1. Between two steps both feet are off the ground and the body is at its highest; a foot on the ground stays put.
    #[must_use]
    pub fn run(&self, base: &PlushRigPose, distance: f32, amount: f32) -> PlushRigPose {
        let tread = Tread {
            phase: self.run_fraction(distance),
            runs: 1.0,
        };
        self.tread(base, tread, amount)
    }
}

#[cfg(test)]
mod tests {
    #[cfg(not(target_family = "wasm"))]
    mod property_run;
}
