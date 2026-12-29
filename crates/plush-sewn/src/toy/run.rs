use loom_render::Vec3;
use plushspec::PlushRigPose;

use super::walk::Stride;
use crate::count::{finite, mix, turned};
use plush_loom::{Ankle, Cue, Foot, Mark, Posture};

const PLANTED: f32 = 0.34;
const FLIGHT: f32 = 0.5 - PLANTED;
const LONGER: f32 = 1.85;
const HOP: f32 = 0.07;
const TAU: f32 = std::f32::consts::TAU;

struct Footing {
    ahead: f32,
    high: f32,
    tilt: f32,
}

fn footing(phase: f32) -> Footing {
    let phase = phase.rem_euclid(1.0);
    let air = 1.0 - PLANTED;
    if phase >= air {
        let t = (phase - air) / PLANTED;
        return Footing {
            ahead: 1.0 - 2.0 * t,
            high: 0.0,
            tilt: 0.0,
        };
    }
    let t = phase / air;
    let turn = (t * std::f32::consts::PI).sin();
    Footing {
        ahead: -(t * std::f32::consts::PI).cos() - 0.35 * turn * (1.0 - t),
        high: turn * mix(1.25, 0.65, t),
        tilt: 58.0 * turn * (1.0 - t) - 16.0 * turn * t,
    }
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
        let cycle = 2.0 * self.leap();
        if cycle > 0.0 {
            turned(distance / cycle)
        } else {
            0.0
        }
    }

    /// The footfalls of a run as fractions of [`Stride::run_fraction`].
    #[must_use]
    pub const fn run_marks() -> [Mark; 2] {
        [
            Mark {
                cue: Cue::Footfall(Foot::Left),
                at: 1.0 - PLANTED,
            },
            Mark {
                cue: Cue::Footfall(Foot::Right),
                at: 0.5 - PLANTED,
            },
        ]
    }

    /// The run over `base` after `distance`; `amount` blends it in from 0 to 1. Between two steps both feet are off the ground and the body is at its highest; a foot on the ground stays put.
    #[must_use]
    pub fn run(&self, base: &PlushRigPose, distance: f32, amount: f32) -> PlushRigPose {
        let amount = finite(amount, 0.0).clamp(0.0, 1.0);
        if amount <= 0.0 || base.lie.0 {
            return base.clone();
        }
        let phase = self.run_fraction(distance);
        let feet = [footing(phase), footing(phase + 0.5)];
        let far = PLANTED * self.leap() * amount;
        let landing = self.leg - (self.leg * self.leg - far * far).max(0.0).sqrt();
        let hop = (2.0 * TAU * (phase - FLIGHT * 0.5)).cos() - (TAU * FLIGHT).cos();
        let rise = self.leg * HOP * hop * amount - landing;
        let mut posture = Posture::standing(&self.shape, base);
        for (ankle, foot) in posture.ankles.iter_mut().zip(&feet) {
            let up = foot.high * self.leg * 0.62 * amount;
            *ankle = Ankle {
                at: ankle.at + Vec3::new(0.0, up, foot.ahead * far),
                pitch: ankle.pitch + foot.tilt * amount,
            };
        }
        let stroll = (phase * TAU + 0.35).cos();
        let sway = (phase * TAU - 0.5).sin();
        let pose = &mut posture.pose;
        pose.y += rise;
        pose.roll -= self.waddle * 0.55 * sway * amount;
        pose.lean += 13.0 * amount;
        pose.head[0] -= 9.0 * amount;
        pose.head[2] += self.waddle * 0.4 * sway * amount;
        pose.arm_l[0] += (self.swing * 1.35 * -stroll + 4.0) * amount;
        pose.arm_r[0] += (self.swing * 1.35 * stroll + 4.0) * amount;
        pose.elbow_l += 62.0 * amount;
        pose.elbow_r += 62.0 * amount;
        pose.tail += 12.0 * (phase * 2.0 * TAU).sin() * amount;
        posture.grounded(&self.shape)
    }
}

#[cfg(test)]
mod tests {
    #[cfg(not(target_family = "wasm"))]
    mod property_run;
}
