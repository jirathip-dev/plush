use std::f32::consts::{PI, TAU};

use loom_render::Vec3;
use plushspec::PlushRigPose;

use super::walk::{Stride, arms, some_of, stepped};
use crate::count::{finite, mix, turned};

pub(super) const WALKS: f32 = 0.6;
pub(super) const RUNS: f32 = 0.34;
pub(super) const LONGER: f32 = 1.85;
const HOP: f32 = 0.07;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Tread {
    pub phase: f32,
    pub runs: f32,
}

fn walking(t: f32) -> Vec3 {
    let turn = t * PI;
    Vec3::new(-turn.cos(), turn.sin(), 24.0 * (2.0 * turn).sin())
}

fn running(t: f32) -> Vec3 {
    let turn = (t * PI).sin();
    Vec3::new(
        -(t * PI).cos() - 0.35 * turn * (1.0 - t),
        turn * mix(1.25, 0.65, t),
        58.0 * turn * (1.0 - t) - 16.0 * turn * t,
    )
}

impl Tread {
    pub fn long(self) -> f32 {
        mix(1.0, LONGER, self.runs)
    }

    fn reach(self) -> f32 {
        mix(WALKS, RUNS * LONGER, self.runs)
    }

    pub fn lands(self) -> f32 {
        1.0 - self.reach() / self.long()
    }

    pub fn feet(self) -> [f32; 2] {
        [self.phase, self.phase + 0.5].map(turned)
    }
}

pub(super) fn mean_turns([from, to]: [[f32; 2]; 2], fades: f32) -> f32 {
    let long = |[_, runs]: [f32; 2]| Tread { phase: 0.0, runs }.long();
    let [was, aim] = [from, to].map(|end| long(end).recip());
    if fades > 0.0 {
        let [first, last] = [from, to].map(|end| end[0] * long(end));
        let (grows, closed) = (last / first - 1.0, -(-fades).exp_m1());
        let kept = if grows.abs() > 1e-6 {
            finite((grows * closed).ln_1p() / grows, 0.0)
        } else {
            closed
        };
        mix(aim, was, kept / fades)
    } else {
        was
    }
}

impl Stride {
    pub(super) fn tread(&self, base: &PlushRigPose, tread: Tread, amount: f32) -> PlushRigPose {
        let Some(amount) = some_of(base, amount) else {
            return base.clone();
        };
        let (lands, runs) = (tread.lands(), tread.runs);
        let far = tread.reach() * self.step * amount;
        let dip = |ahead: f32| self.leg - (self.leg * self.leg - ahead * ahead).max(0.0).sqrt();
        let landing = dip(far);
        let (mut under, mut flies) = (0.0_f32, true);
        let feet = tread.feet().map(|phase| {
            if phase >= lands {
                let ahead = far * (1.0 - 2.0 * (phase - lands) / (1.0 - lands));
                under = under.max(dip(ahead));
                flies = false;
                return (Vec3::Z * ahead, 0.0);
            }
            let t = phase / lands;
            let lifts = |air: Vec3, lift: f32| air * Vec3::new(far, lift * amount, amount);
            let walk = lifts(walking(t), self.lift);
            let by = walk.lerp(lifts(running(t), self.leg * 0.62), runs);
            (Vec3::new(0.0, by.y, by.x), by.z)
        });
        if flies {
            under = landing;
        }
        let flight = lands - 0.5;
        let hop = (2.0 * TAU * (tread.phase - flight * 0.5)).cos() - (TAU * flight).cos();
        let mut posture = stepped(&self.shape, base, feet);
        let pose = &mut posture.pose;
        pose.y += self.leg * HOP * hop * runs * amount - mix(under, landing, runs);
        self.sways(pose, tread, amount);
        posture.grounded(&self.shape)
    }

    fn sways(&self, pose: &mut PlushRigPose, tread: Tread, amount: f32) {
        let turn = tread.phase * TAU;
        let (walk, run) = ((1.0 - tread.runs) * amount, tread.runs * amount);
        let (sway, stroll) = ((turn - 0.2 * TAU).sin() * walk, (turn + 0.6).cos() * walk);
        let (rock, pump) = ((turn - 0.5).sin() * run, (turn + 0.35).cos() * run);
        pose.y -= self.crouch * walk;
        pose.roll -= self.waddle * (sway + 0.55 * rock);
        pose.lean += 3.0 * walk + 13.0 * run;
        pose.head[2] += self.waddle * (0.6 * sway + 0.4 * rock);
        pose.head[0] -= 3.0 * walk + 9.0 * run;
        let swing = self.swing * (stroll + 1.35 * pump);
        let ahead = 4.0 * run;
        arms(
            pose,
            [ahead - swing, ahead + swing],
            0.0,
            12.0 * walk + 62.0 * run,
        );
        pose.tail += (2.0 * turn).sin() * (6.0 * walk + 12.0 * run);
    }
}

#[cfg(test)]
mod tests {
    #[cfg(not(target_family = "wasm"))]
    mod property_gait;
}
