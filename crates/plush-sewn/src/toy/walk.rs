use loom_render::Vec3;
use plushspec::PlushRigPose;

use super::gait::{Tread, WALKS};
use crate::count::{finite, mix, turned, unit};
use crate::pattern::Pattern;
use plush_loom::{BodyShape, Cue, Foot, Mark, Posture, frame_mat4};

const RAISED: f32 = 80.0;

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

pub(super) fn cycle(distance: f32, step: f32) -> f32 {
    let cycle = 2.0 * step;
    if cycle > 0.0 {
        turned(distance / cycle)
    } else {
        0.0
    }
}

pub(super) const fn footfalls([left, right]: [f32; 2]) -> [Mark; 2] {
    [
        Mark::new(Cue::Footfall(Foot::Left), left),
        Mark::new(Cue::Footfall(Foot::Right), right),
    ]
}

pub(super) fn some_of(base: &PlushRigPose, amount: f32) -> Option<f32> {
    let amount = unit(amount);
    (amount > 0.0 && !base.lie.0).then_some(amount)
}

pub(super) fn stepped(shape: &BodyShape, base: &PlushRigPose, feet: [(Vec3, f32); 2]) -> Posture {
    let mut posture = Posture::standing(shape, base);
    for (ankle, (by, pitch)) in posture.ankles.iter_mut().zip(feet) {
        ankle.at += by;
        ankle.pitch += pitch;
    }
    posture
}

pub(super) fn arms(pose: &mut PlushRigPose, [left, right]: [f32; 2], wide: f32, elbows: f32) {
    pose.arm_l[0] += left;
    pose.arm_r[0] += right;
    pose.arm_l[1] -= wide;
    pose.arm_r[1] += wide;
    pose.elbow_l += elbows;
    pose.elbow_r += elbows;
}

impl Stride {
    /// The walk that suits a pattern's legs, width and weight.
    #[must_use]
    pub fn of(pattern: &Pattern) -> Self {
        let shape = pattern.shape();
        let rig = &shape.rig;
        let leg = shape.leg_length();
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
        cycle(distance, self.step)
    }

    /// The footfalls as fractions of [`Stride::fraction`].
    #[must_use]
    pub const fn marks() -> [Mark; 2] {
        footfalls([1.0 - WALKS, 1.5 - WALKS])
    }

    /// The step over `base` after walking `distance`; `amount` blends it in from 0 to 1. A foot on the ground stays put.
    #[must_use]
    pub fn pose(&self, base: &PlushRigPose, distance: f32, amount: f32) -> PlushRigPose {
        let tread = Tread {
            phase: self.fraction(distance),
            runs: 0.0,
        };
        self.tread(base, tread, amount)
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
    let leg = shape.leg_length();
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
    use crate::count::tests::velvet;

    #[cfg(not(target_family = "wasm"))]
    mod property_walk;

    pub(in crate::toy) fn stepping(step: f32) -> Stride {
        Stride {
            step,
            ..Stride::of(&velvet())
        }
    }

    #[test]
    fn a_fraction_is_under_one() {
        let stride = stepping(0.3);
        assert!(stride.fraction(-1e-9) < 1.0);
        assert!(stride.run_fraction(-1e-9) < 1.0);
    }
}
