use std::f32::consts::{PI, TAU};

use loom_render::{Mat4, Vec3};
use plushspec::PlushRigPose;
use plushspec::rig::Frame;

use crate::Lump;
use crate::articulated::{BodyShape, extent, frame_mat4};
use crate::face::part;

const STEP_LIFT: f32 = 0.15;
const HIGH: f32 = 0.75;
const LOOKS: u8 = 32;
const KEPT: f32 = 0.3;
const EASED: f32 = 0.35;
const GIVE: f32 = 0.012;
const AHEAD: f32 = 0.4;
const STRETCHED: f32 = 0.6;

/// Where an ankle is held, and the foot's pitch in degrees.
#[derive(Clone, Copy, Debug)]
pub struct Ankle {
    pub at: Vec3,
    pub pitch: f32,
}

impl Ankle {
    pub(crate) fn step(self, to: Self, feet: f32, leg: f32) -> Self {
        let arc = 4.0 * feet * (1.0 - feet) * STEP_LIFT;
        let mut at = self.at.lerp(to.at, feet);
        let drop = self.at.y - to.at.y;
        let moved = if drop < 0.0 {
            feet * feet
        } else {
            let early = 2.0 * feet * (1.0 - feet) * (1.0 - feet);
            feet + early * (drop / (HIGH * leg)).min(1.0)
        };
        at.y = self.at.y - drop * moved + arc * (to.at - self.at).with_y(0.0).length();
        Self {
            at,
            pitch: self.pitch + (to.pitch - self.pitch) * moved,
        }
    }

    pub(crate) fn gives(self, shape: &BodyShape) -> f32 {
        let ahead = (self.at.z - shape.rig.hip_joint[2]) / shape.leg_length();
        GIVE * part((ahead - AHEAD) / (STRETCHED - AHEAD))
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Climb {
    pub(crate) need: f32,
    pub(crate) whole: f32,
    pub(crate) thighs: [f32; 2],
}

impl Climb {
    pub(crate) fn until(self, next: Self) -> f32 {
        let mut sides = self.thighs.iter().zip(next.thighs);
        let swings = sides.any(|(a, b)| a * b < 0.0 && (a - b).abs() < 180.0);
        let whole = if swings {
            self.whole.max(next.whole)
        } else {
            0.0
        };
        self.need.max(whole)
    }
}

pub(crate) fn legs(
    shape: &BodyShape,
    pose: &PlushRigPose,
    ankle: Ankle,
    side: f32,
    knee: f32,
) -> ([f32; 2], f32, f32) {
    let rig = &shape.rig;
    let (thigh, shin) = (Vec3::from(rig.knee), Vec3::from(rig.ankle));
    let [x, y, z] = rig.hip_joint;
    let joint = Vec3::new(side * x, y + pose.y, z);
    let bend = if knee.to_radians() < straight(thigh, shin) {
        -1.0
    } else {
        1.0
    };
    let [pitch, roll, knee] = reach(thigh, shin, ankle.at - joint, bend).map(f32::to_degrees);
    ([pitch, roll], knee, ankle.pitch)
}

pub(crate) fn reach(thigh: Vec3, shin: Vec3, aim: Vec3, bend: f32) -> [f32; 3] {
    let along = thigh.y * shin.y + thigh.z * shin.z;
    let across = thigh.z * shin.y - thigh.y * shin.z;
    let radius = along.hypot(across);
    let want = (aim.length_squared() - thigh.length_squared() - shin.length_squared()) * 0.5
        - thigh.x * shin.x;
    let fold = if radius > 0.0 {
        (want / radius).clamp(-1.0, 1.0).acos()
    } else {
        0.0
    };
    let knee = straight(thigh, shin) + fold.copysign(bend);
    let end = end(thigh, shin, knee);
    let side = end.x.hypot(end.y);
    let roll = if side > 0.0 {
        near(-(aim.x / side).clamp(-1.0, 1.0).acos() - end.y.atan2(end.x))
    } else {
        0.0
    };
    let down = roll.sin() * end.x + roll.cos() * end.y;
    let pitch = near(aim.z.atan2(aim.y) - end.z.atan2(down));
    [pitch, roll, knee]
}

#[derive(Clone, Copy)]
pub(crate) struct Detour {
    out: Vec3,
    nearest: f32,
}

impl Detour {
    pub(crate) const NONE: Self = Self {
        out: Vec3::ZERO,
        nearest: 0.5,
    };

    pub(crate) fn of(leg: f32, path: impl Fn(f32) -> (f32, Vec3)) -> Self {
        let step = f32::from(LOOKS).recip();
        let looks = (1..LOOKS).map(|look| f32::from(look) * step);
        let gaps = looks.map(|t| (t, gap(path(t).1)));
        let Some((t, near)) = gaps.min_by(|a, b| a.1.total_cmp(&b.1)) else {
            return Self::NONE;
        };
        let (nearest, at) = path(t);
        if near * 2.0 >= leg || aside(leg, near, at.x) == 0.0 {
            return Self::NONE;
        }
        let along = path(t + step).1 - path(t - step).1;
        let across = Vec3::new(0.0, -along.z, along.y).normalize_or_zero();
        let off = across.dot(at);
        let out = across * (KEPT * leg - off.abs()).max(0.0).copysign(off);
        Self {
            out: out + Vec3::X * aside(leg, gap(at + out), at.x),
            nearest,
        }
    }

    pub(crate) fn at(self, share: f32) -> Vec3 {
        let (since, left) = (self.nearest.max(EASED), (1.0 - self.nearest).max(EASED));
        let part = (share / since).min((1.0 - share) / left);
        self.out * part * (2.0 - part)
    }
}

fn gap(at: Vec3) -> f32 {
    at.y.hypot(at.z)
}

fn aside(leg: f32, gap: f32, x: f32) -> f32 {
    let room = (1.0 - (2.0 * gap / leg).powi(2)).max(0.0).sqrt();
    let side = |room: f32| (leg * leg * (1.0 + room) * 0.5 - gap * gap).max(0.0).sqrt();
    let (folded, long, own) = (side(-room), side(room), x.abs());
    let by = if own <= folded || own >= long {
        0.0
    } else if own - folded < long - own {
        folded - own
    } else {
        long - own
    };
    by * x.signum()
}

pub(crate) fn straight(thigh: Vec3, shin: Vec3) -> f32 {
    let along = thigh.y * shin.y + thigh.z * shin.z;
    let across = thigh.z * shin.y - thigh.y * shin.z;
    across.atan2(along)
}

fn end(thigh: Vec3, shin: Vec3, knee: f32) -> Vec3 {
    let (s, c) = knee.sin_cos();
    thigh + Vec3::new(shin.x, shin.y * c - shin.z * s, shin.y * s + shin.z * c)
}

fn near(angle: f32) -> f32 {
    (angle + PI).rem_euclid(TAU) - PI
}

pub(crate) fn rest(shape: &BodyShape) -> Vec3 {
    let rig = &shape.rig;
    Vec3::from(rig.hip_joint) + Vec3::from(rig.knee) + Vec3::from(rig.ankle)
}

pub(crate) fn lowest_on(bone: &Frame, own: Lump) -> f32 {
    let bone = frame_mat4(bone);
    bone.transform_point3(own.at).y - extent(&bone, own.size, Vec3::Y)
}

pub(crate) fn sole(foot: Lump, pitch: f32) -> f32 {
    let turn = Mat4::from_rotation_x(pitch.to_radians());
    extent(&turn, foot.size, Vec3::Y) - turn.transform_vector3(foot.at).y
}

#[cfg(test)]
mod tests {
    #[cfg(not(target_family = "wasm"))]
    mod property_leg;
}
