use loom_render::Vec3;
use plushspec::PlushRigPose;

use crate::count::{finite, mix, turned};
use crate::pattern::Pattern;
use plush_loom::{Ankle, BodyShape, Cue, Foot, Mark, Posture, frame_mat4};

const PLANTED: f32 = 0.6;
const RAISED: f32 = 80.0;
const TAU: f32 = std::f32::consts::TAU;

/// How one build walks: long quick steps for a light toy, short rolling ones for a heavy wide one.
#[derive(Clone, Debug, PartialEq)]
pub struct Stride {
    pub(super) shape: BodyShape,
    pub(super) leg: f32,
    /// The distance of one step.
    pub step: f32,
    /// How high a foot is lifted.
    pub lift: f32,
    /// How far the body dips under its highest point, beyond what the legs ask for.
    pub crouch: f32,
    /// How far it rolls over each foot, in degrees.
    pub waddle: f32,
    /// How far the arms swing, in degrees.
    pub swing: f32,
}

struct Footing {
    ahead: f32,
    high: f32,
    tilt: f32,
    down: bool,
}

fn footing(phase: f32) -> Footing {
    let phase = phase.rem_euclid(1.0);
    let air = 1.0 - PLANTED;
    if phase >= air {
        return Footing {
            ahead: 1.0 - 2.0 * (phase - air) / PLANTED,
            high: 0.0,
            tilt: 0.0,
            down: true,
        };
    }
    let t = phase / air;
    Footing {
        ahead: -(t * std::f32::consts::PI).cos(),
        high: (t * std::f32::consts::PI).sin(),
        tilt: 24.0 * (t * TAU).sin(),
        down: false,
    }
}

impl Stride {
    /// The walk that suits a pattern's legs, width and weight.
    #[must_use]
    pub fn of(pattern: &Pattern) -> Self {
        let shape = pattern.shape();
        let rig = &shape.rig;
        let part = |[_, y, z]: [f32; 3]| y.hypot(z);
        let leg = part(rig.knee) + part(rig.ankle);
        let heavy = finite(pattern.weight, 0.5).clamp(0.0, 1.0);
        let wide = (rig.hip_joint[0] / leg.max(1e-3)).clamp(0.2, 1.4);
        Self {
            leg,
            step: leg * mix(1.15, 0.80, heavy),
            lift: leg * mix(0.42, 0.24, heavy),
            crouch: leg * mix(0.02, 0.07, heavy),
            waddle: mix(3.0, 8.0, heavy) * mix(0.7, 1.3, wide),
            swing: mix(32.0, 17.0, heavy),
            shape,
        }
    }

    /// Where path distance `distance` falls in the cycle of two steps, in [0, 1).
    #[must_use]
    pub fn fraction(&self, distance: f32) -> f32 {
        let cycle = 2.0 * self.step;
        if cycle > 0.0 {
            turned(distance / cycle)
        } else {
            0.0
        }
    }

    /// The footfalls as fractions of [`Stride::fraction`].
    #[must_use]
    pub const fn marks() -> [Mark; 2] {
        [
            Mark {
                cue: Cue::Footfall(Foot::Left),
                at: 1.0 - PLANTED,
            },
            Mark {
                cue: Cue::Footfall(Foot::Right),
                at: 1.5 - PLANTED,
            },
        ]
    }

    /// The step over `base` after walking `distance`; `amount` blends it in from 0 to 1. A foot on the ground stays put.
    #[must_use]
    pub fn pose(&self, base: &PlushRigPose, distance: f32, amount: f32) -> PlushRigPose {
        let amount = finite(amount, 0.0).clamp(0.0, 1.0);
        if amount <= 0.0 || base.lie.0 {
            return base.clone();
        }
        let phase = self.fraction(distance);
        let feet = [footing(phase), footing(phase + 0.5)];
        let far = PLANTED * self.step * amount;
        let mut posture = Posture::standing(&self.shape, base);
        let mut dip = 0.0_f32;
        for (ankle, foot) in posture.ankles.iter_mut().zip(&feet) {
            let ahead = foot.ahead * far;
            *ankle = Ankle {
                at: ankle.at + Vec3::new(0.0, foot.high * self.lift * amount, ahead),
                pitch: ankle.pitch + foot.tilt * amount,
            };
            if foot.down {
                let tall = (self.leg * self.leg - ahead * ahead).max(0.0).sqrt();
                dip = dip.max(self.leg - tall);
            }
        }
        let pose = &mut posture.pose;
        let (sway, stroll) = (
            (phase * TAU - 0.4 * TAU * 0.5).sin(),
            (phase * TAU + 0.6).cos(),
        );
        pose.y -= dip + self.crouch * amount;
        pose.roll -= self.waddle * sway * amount;
        pose.lean += 3.0 * amount;
        pose.head[2] += self.waddle * 0.6 * sway * amount;
        pose.head[0] -= 3.0 * amount;
        pose.arm_l[0] += self.swing * stroll * -amount;
        pose.arm_r[0] += self.swing * stroll * amount;
        pose.elbow_l += 12.0 * amount;
        pose.elbow_r += 12.0 * amount;
        pose.tail += 6.0 * (phase * 2.0 * TAU).sin() * amount;
        posture.grounded(&self.shape)
    }
}

/// `base` sitting on a seat this high, or on the floor with its feet straight ahead and its paws on its lap.
#[must_use]
pub fn seated(shape: &BodyShape, base: &PlushRigPose, seat: f32) -> PlushRigPose {
    let seat = finite(seat, 0.0).max(0.0);
    let mut low = Posture::standing(shape, base);
    low.sink = 1.0;
    let rest = low.clone().grounded(shape).y;
    low.sink = 0.0;
    low.pose.y = rest + seat;
    let part = |[_, y, z]: [f32; 3]| y.hypot(z);
    let leg = part(shape.rig.knee) + part(shape.rig.ankle);
    let hip = shape.rig.hip_joint[1] + low.pose.y;
    let foot = shape.foot.size;
    let waist = shape.rig.hips[1] + low.pose.y + shape.torso.at.y - shape.torso.size.y * 0.14;
    let rise = ((waist * 0.62 - foot.y) / foot.z.max(1e-3))
        .clamp(0.05, 0.95)
        .asin();
    let floor = seat < leg * 0.3;
    for (ankle, side) in low.ankles.iter_mut().zip([-1.0, 1.0]) {
        let heel = (foot.z * 0.5 - shape.foot.at.z) * rise.sin()
            + (foot.y * 0.5 - shape.foot.at.y) * rise.cos();
        let drop = (hip - ankle.at.y).clamp(0.0, leg * 0.75);
        ankle.at.y = if floor {
            heel.max(ankle.at.y)
        } else {
            hip - drop
        };
        let down = hip - ankle.at.y;
        ankle.at.z += (leg * leg * 0.97 - down * down).max(0.0).sqrt();
        ankle.at.x += side * leg * 0.16;
        ankle.pitch = if floor { -rise.to_degrees() } else { 0.0 };
    }
    let pose = low.grounded(shape);
    if floor { rested(shape, &pose) } else { pose }
}

fn rested(shape: &BodyShape, pose: &PlushRigPose) -> PlushRigPose {
    let raised = |by: [f32; 2]| {
        let mut own = pose.clone();
        own.arm_l[0] -= by[0];
        own.arm_r[0] -= by[1];
        own
    };
    let tip = shape.foot.at + shape.foot.size * Vec3::new(0.0, 0.5, 0.5);
    let shoes = shape.rig.skeleton(pose, 0.0, 0.0).shoe;
    let tops = shoes.map(|shoe| frame_mat4(&shoe).transform_point3(tip).y);
    let high = tops[0].max(tops[1]) + shape.paw.size.y * 0.5 + shape.foot.size.y * 0.3;
    let low = |by: [f32; 2]| {
        let paws = shape.rig.skeleton(&raised(by), 0.0, 0.0).paw;
        paws.map(|[_, y, _]| y < high)
    };
    let (mut by, mut part) = ([0.0; 2], RAISED);
    let under = low(by);
    while part > 0.5 {
        part *= 0.5;
        let next = by.map(|by| by + part);
        for ((by, next), low) in by.iter_mut().zip(next).zip(low(next)) {
            *by = if low { next } else { *by };
        }
    }
    let [left, right] = under;
    raised([
        if left { by[0] } else { 0.0 },
        if right { by[1] } else { 0.0 },
    ])
}

#[cfg(test)]
pub(super) mod tests {
    use super::Stride;
    use crate::pattern::Build;
    use crate::stuff::Fabric;

    #[cfg(not(target_family = "wasm"))]
    mod property_walk;

    pub(in crate::toy) fn stepping(step: f32) -> Stride {
        let pattern = Build::default().pattern(Fabric::VELVET.dyed([0.5; 3]));
        Stride {
            step,
            ..Stride::of(&pattern)
        }
    }

    #[test]
    fn a_fraction_is_under_one() {
        let stride = stepping(0.3);
        assert!(stride.fraction(-1e-9) < 1.0);
        assert!(stride.run_fraction(-1e-9) < 1.0);
    }
}
