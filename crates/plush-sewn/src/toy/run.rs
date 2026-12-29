use std::f32::consts::{PI, TAU};

use loom_render::Vec3;
use plushspec::PlushRigPose;

use super::walk::{Stride, arms, cycle, footfalls, footing, some_of, stepped};
use crate::count::mix;
use plush_loom::Mark;

const PLANTED: f32 = 0.34;
const FLIGHT: f32 = 0.5 - PLANTED;
const LONGER: f32 = 1.85;
const HOP: f32 = 0.07;

fn air(t: f32) -> [f32; 3] {
    let turn = (t * PI).sin();
    [
        -(t * PI).cos() - 0.35 * turn * (1.0 - t),
        turn * mix(1.25, 0.65, t),
        58.0 * turn * (1.0 - t) - 16.0 * turn * t,
    ]
}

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
        footfalls([1.0 - PLANTED, 0.5 - PLANTED])
    }

    /// The run over `base` after `distance`; `amount` blends it in from 0 to 1. Between two steps both feet are off the ground and the body is at its highest; a foot on the ground stays put.
    #[must_use]
    pub fn run(&self, base: &PlushRigPose, distance: f32, amount: f32) -> PlushRigPose {
        let Some(amount) = some_of(base, amount) else {
            return base.clone();
        };
        let phase = self.run_fraction(distance);
        let far = PLANTED * self.leap() * amount;
        let landing = self.leg - (self.leg * self.leg - far * far).max(0.0).sqrt();
        let hop = (2.0 * TAU * (phase - FLIGHT * 0.5)).cos() - (TAU * FLIGHT).cos();
        let rise = self.leg * HOP * hop * amount - landing;
        let feet = [phase, phase + 0.5].map(|phase| {
            let ([ahead, high, tilt], _) = footing(phase, PLANTED, air);
            let up = high * self.leg * 0.62 * amount;
            (Vec3::new(0.0, up, ahead * far), tilt * amount)
        });
        let mut posture = stepped(&self.shape, base, feet);
        let stroll = (phase * TAU + 0.35).cos();
        let sway = (phase * TAU - 0.5).sin();
        let pose = &mut posture.pose;
        pose.y += rise;
        pose.roll -= self.waddle * 0.55 * sway * amount;
        pose.lean += 13.0 * amount;
        pose.head[0] -= 9.0 * amount;
        pose.head[2] += self.waddle * 0.4 * sway * amount;
        let swing = [-stroll, stroll].map(|way| (self.swing * 1.35 * way + 4.0) * amount);
        arms(pose, swing, 0.0, 62.0 * amount);
        pose.tail += 12.0 * (phase * 2.0 * TAU).sin() * amount;
        posture.grounded(&self.shape)
    }
}

#[cfg(test)]
mod tests {
    #[cfg(not(target_family = "wasm"))]
    mod property_run;
}
