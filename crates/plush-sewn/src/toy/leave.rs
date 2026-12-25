use loom_render::Vec3;
use plushspec::PlushRigPose;

use crate::count::{finite, mix, turned};
use plush_loom::{BodyShape, Posture};

const TAU: f32 = std::f32::consts::TAU;

fn long(shape: &BodyShape) -> f32 {
    let part = |[_, y, z]: [f32; 3]| y.hypot(z);
    part(shape.rig.knee) + part(shape.rig.ankle)
}

/// `base` in the air: `climb` is 1 on the way up, 0 at the top and -1 falling fast. The host lifts the toy; its feet hang from its own place.
#[must_use]
pub fn airborne(shape: &BodyShape, base: &PlushRigPose, climb: f32, amount: f32) -> PlushRigPose {
    let (climb, amount) = (
        finite(climb, 0.0).clamp(-1.0, 1.0),
        finite(amount, 0.0).clamp(0.0, 1.0),
    );
    if amount <= 0.0 || base.lie.0 {
        return base.clone();
    }
    let leg = long(shape);
    let (up, down) = (climb.max(0.0), (-climb).max(0.0));
    let top = 1.0 - climb.abs();
    let mut posture = Posture::standing(shape, base);
    for (side, ankle) in [(-1.0_f32, 0), (1.0, 1)] {
        if let Some(ankle) = posture.ankles.get_mut(ankle) {
            let fore = if side > 0.0 { 1.0 } else { -1.0 };
            let lift = leg * (0.16 * up + (0.42 - 0.10 * fore) * top + 0.12 * down);
            let ahead = leg * fore * (0.34 * up + 0.24 * top + 0.12 * down);
            ankle.at += Vec3::new(side * leg * 0.06 * down, lift, ahead) * amount;
            ankle.pitch += (34.0 * up + 16.0 * top - 10.0 * down) * amount;
        }
    }
    let pose = &mut posture.pose;
    pose.lean += (6.0 * up - 4.0 * down) * amount;
    pose.head[0] += (-10.0 * up + 9.0 * down) * amount;
    let reach = mix(-62.0, -40.0, top) * (1.0 - down) - 24.0 * down;
    pose.arm_l[0] += (reach + 18.0 * up) * amount;
    pose.arm_r[0] += (reach - 18.0 * up) * amount;
    let spread = 30.0 * top + 66.0 * down + 12.0 * up;
    pose.arm_l[1] -= spread * amount;
    pose.arm_r[1] += spread * amount;
    pose.elbow_l += (30.0 * (1.0 - down) + 8.0) * amount;
    pose.elbow_r += (30.0 * (1.0 - down) + 8.0) * amount;
    pose.tail -= 20.0 * climb * amount;
    posture.grounded(shape)
}

/// `base` paddling: `phase` runs 0 to 1 a stroke, `speed` from treading water at 0 to swimming at 1. The host sets how deep the toy floats.
#[must_use]
pub fn swimming(
    shape: &BodyShape,
    base: &PlushRigPose,
    [phase, speed]: [f32; 2],
    amount: f32,
) -> PlushRigPose {
    let amount = finite(amount, 0.0).clamp(0.0, 1.0);
    if amount <= 0.0 || base.lie.0 {
        return base.clone();
    }
    let (phase, speed) = (turned(phase), finite(speed, 0.0).clamp(0.0, 1.0));
    let leg = long(shape);
    let mut posture = Posture::standing(shape, base);
    for (side, ankle) in [(0.0, 0), (0.5, 1)] {
        if let Some(ankle) = posture.ankles.get_mut(ankle) {
            let kick = ((phase * 2.0 + side) * TAU).sin();
            let back = leg * (0.16 * kick - 0.55 * speed);
            let lift = leg * (0.20 + 0.10 * kick + 0.24 * speed);
            ankle.at += Vec3::new(0.0, lift, back) * amount;
            ankle.pitch += (26.0 + 26.0 * speed) * amount;
        }
    }
    let (sweep, reach) = ((phase * TAU).sin(), (phase * TAU).cos());
    let pose = &mut posture.pose;
    pose.lean += mix(4.0, 34.0, speed) * amount;
    pose.head[0] -= mix(4.0, 29.0, speed) * amount;
    let arms = mix(-50.0, -72.0, speed) + 14.0 * reach;
    pose.arm_l[0] += arms * amount;
    pose.arm_r[0] += arms * amount;
    let wide = mix(32.0, 26.0, speed) + 22.0 * sweep;
    pose.arm_l[1] -= wide * amount;
    pose.arm_r[1] += wide * amount;
    pose.elbow_l += (24.0 + 14.0 * reach) * amount;
    pose.elbow_r += (24.0 + 14.0 * reach) * amount;
    pose.tail += 16.0 * sweep * amount;
    posture.grounded(shape)
}
