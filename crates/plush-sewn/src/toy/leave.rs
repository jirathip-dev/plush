use std::f32::consts::TAU;

use loom_render::Vec3;
use plushspec::PlushRigPose;

use super::walk::{arms, some_of, stepped};
use crate::count::{finite, mix, turned, unit};
use plush_loom::BodyShape;

/// `base` in the air: `climb` is 1 on the way up, 0 at the top and -1 falling fast. The host lifts the toy; its feet hang from its own place.
#[must_use]
pub fn airborne(shape: &BodyShape, base: &PlushRigPose, climb: f32, amount: f32) -> PlushRigPose {
    let Some(amount) = some_of(base, amount) else {
        return base.clone();
    };
    let climb = finite(climb, 0.0).clamp(-1.0, 1.0);
    let leg = shape.leg_length();
    let (up, down) = (climb.max(0.0), (-climb).max(0.0));
    let top = 1.0 - climb.abs();
    let feet = [-1.0_f32, 1.0].map(|side| {
        let lift = leg * (0.16 * up + (0.42 - 0.10 * side) * top + 0.12 * down);
        let ahead = leg * side * (0.34 * up + 0.24 * top + 0.12 * down);
        let by = Vec3::new(side * leg * 0.06 * down, lift, ahead) * amount;
        (by, (34.0 * up + 16.0 * top - 10.0 * down) * amount)
    });
    let mut posture = stepped(shape, base, feet);
    let pose = &mut posture.pose;
    pose.lean += (6.0 * up - 4.0 * down) * amount;
    pose.head[0] += (-10.0 * up + 9.0 * down) * amount;
    let reach = mix(-62.0, -40.0, top) * (1.0 - down) - 24.0 * down;
    let swing = [18.0, -18.0].map(|by| (reach + by * up) * amount);
    let spread = 30.0 * top + 66.0 * down + 12.0 * up;
    let elbows = (30.0 * (1.0 - down) + 8.0) * amount;
    arms(pose, swing, spread * amount, elbows);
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
    let Some(amount) = some_of(base, amount) else {
        return base.clone();
    };
    let (phase, speed) = (turned(phase), unit(speed));
    let leg = shape.leg_length();
    let feet = [0.0, 0.5].map(|side| {
        let kick = ((phase * 2.0 + side) * TAU).sin();
        let back = leg * (0.16 * kick - 0.55 * speed);
        let lift = leg * (0.20 + 0.10 * kick + 0.24 * speed);
        let by = Vec3::new(0.0, lift, back) * amount;
        (by, (26.0 + 26.0 * speed) * amount)
    });
    let mut posture = stepped(shape, base, feet);
    let (sweep, reach) = ((phase * TAU).sin(), (phase * TAU).cos());
    let pose = &mut posture.pose;
    pose.lean += mix(4.0, 34.0, speed) * amount;
    pose.head[0] -= mix(4.0, 29.0, speed) * amount;
    let swing = (mix(-50.0, -72.0, speed) + 14.0 * reach) * amount;
    let wide = mix(32.0, 26.0, speed) + 22.0 * sweep;
    let elbows = (24.0 + 14.0 * reach) * amount;
    arms(pose, [swing; 2], wide * amount, elbows);
    pose.tail += 16.0 * sweep * amount;
    posture.grounded(shape)
}
