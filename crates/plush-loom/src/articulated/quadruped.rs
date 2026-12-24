use std::f32::consts::{PI, TAU};

use loom_render::{Mat4, Vec3};

use super::shape::extent;
use super::standard::{HEAD, lump, mirrored, push, push_head};
use super::{ArticulatedFrame, ArticulatedPart, HeadShape, Look, Lump, PartSlot};
use crate::gesture::ease;
use crate::leg::reach;
use crate::{Cue, Foot, Idle, Mark};

const STANCE: f32 = 0.75;
const OFFSETS: [f32; 4] = [0.625, 0.125, 0.875, 0.375];

/// A four-legged figure facing +Z with its paws on the ground plane.
#[derive(Clone, Debug, PartialEq)]
pub struct Quadruped {
    pub body: Lump,
    pub belly: Lump,
    pub head: HeadShape,
    pub neck: Vec3,
    pub head_scale: f32,
    pub hips: [Vec3; 2],
    pub thigh: f32,
    pub shin: f32,
    pub leg_width: f32,
    pub foot: Lump,
    pub tail: Lump,
    pub cycle: f32,
    pub lift: f32,
}

/// Rig units and degrees, with sole points on the ground in the order fore left, fore right, hind left, hind right.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct QuadrupedPose {
    pub y: f32,
    pub pitch: f32,
    pub roll: f32,
    pub head: [f32; 3],
    pub tail: [f32; 2],
    pub feet: [Vec3; 4],
}

impl Default for Quadruped {
    fn default() -> Self {
        Self {
            body: lump([0.0, 0.52, 0.0], [0.56, 0.54, 1.02]),
            belly: lump([0.0, -0.06, 0.04], [0.46, 0.46, 0.80]),
            head: HEAD,
            neck: Vec3::new(0.0, 0.34, 0.56),
            head_scale: 0.72,
            hips: [Vec3::new(0.19, -0.06, 0.32), Vec3::new(0.19, -0.06, -0.32)],
            thigh: 0.22,
            shin: 0.22,
            leg_width: 0.18,
            foot: lump([0.0, 0.06, 0.03], [0.19, 0.12, 0.24]),
            tail: lump([0.0, 0.10, -0.50], [0.15, 0.15, 0.38]),
            cycle: 0.40,
            lift: 0.08,
        }
    }
}

impl Quadruped {
    /// Standing at rest with breath and sway. The feet do not move.
    #[must_use]
    pub fn standing(&self, idle: Idle) -> QuadrupedPose {
        self.walking(0.0, 0.0, idle)
    }

    /// The walk after `distance`: a planted foot stays put on the ground at `weight` 1, and `weight` 0 stands.
    #[must_use]
    pub fn walking(&self, distance: f32, weight: f32, idle: Idle) -> QuadrupedPose {
        let turn = self.fraction(distance);
        let weight = if weight.is_finite() {
            weight.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let sway = (turn * TAU).sin() * weight;
        let step = |rest: Vec3, offset: f32| {
            let at = (turn + offset).rem_euclid(1.0);
            let (z, y) = if at < STANCE {
                (0.5 - at / STANCE, 0.0)
            } else {
                let swing = (at - STANCE) / (1.0 - STANCE);
                (ease(swing) - 0.5, (swing * PI).sin())
            };
            rest + Vec3::new(0.0, self.lift * y, self.cycle * STANCE * z) * weight
        };
        let [fore, hind] = self.hips.map(|hip| hip.with_y(0.0));
        let [fl, fr, hl, hr] = OFFSETS;
        QuadrupedPose {
            y: idle.breath * 0.008 + 0.008 * weight * ((2.0 * turn * TAU).cos() - 1.0),
            pitch: 0.0,
            roll: 1.5 * sway,
            head: [
                idle.breath * 1.5 + 3.0 * weight * (2.0 * turn * TAU).sin(),
                idle.sway * 6.0,
                -sway,
            ],
            tail: [idle.breath * 3.0, idle.sway * 12.0 + 10.0 * sway],
            feet: [
                step(mirrored(fore, -1.0), fl),
                step(fore, fr),
                step(mirrored(hind, -1.0), hl),
                step(hind, hr),
            ],
        }
    }

    /// Where `distance` falls in the walk's cycle, in [0, 1).
    #[must_use]
    pub fn fraction(&self, distance: f32) -> f32 {
        if self.cycle.is_finite() && self.cycle > 0.0 && distance.is_finite() {
            distance.rem_euclid(self.cycle) / self.cycle
        } else {
            0.0
        }
    }

    /// The walk's footfalls as fractions of its cycle.
    #[must_use]
    pub const fn marks() -> [Mark; 4] {
        [
            Mark::new(Cue::Footfall(Foot::HindLeft), 0.125),
            Mark::new(Cue::Footfall(Foot::ForeLeft), 0.375),
            Mark::new(Cue::Footfall(Foot::HindRight), 0.625),
            Mark::new(Cue::Footfall(Foot::ForeRight), 0.875),
        ]
    }

    /// Poses every piece, with the carry socket on the back, the tool socket at the mouth and the hat socket.
    #[must_use]
    pub fn articulate(&self, pose: &QuadrupedPose, look: &Look) -> ArticulatedFrame {
        let body = Mat4::from_translation(self.body.at + Vec3::Y * pose.y)
            * Mat4::from_rotation_x(pose.pitch.to_radians())
            * Mat4::from_rotation_z(pose.roll.to_radians());
        let breath = 1.0 + look.idle.breath * 0.025;
        let mut parts = Vec::with_capacity(32);
        let torso = Lump {
            at: Vec3::ZERO,
            size: self.body.size * Vec3::new(breath, breath, 1.0),
        };
        push(&mut parts, PartSlot::Torso, body, torso);
        push(&mut parts, PartSlot::Belly, body, self.belly);
        self.push_tail(&mut parts, body, pose.tail);
        let [nod, turn, tilt] = pose.head.map(f32::to_radians);
        let head = body
            * Mat4::from_translation(self.neck)
            * Mat4::from_rotation_x(nod)
            * Mat4::from_rotation_y(turn)
            * Mat4::from_rotation_z(tilt)
            * Mat4::from_scale(Vec3::splat(self.head_scale));
        push_head(&mut parts, head, &self.head, look);
        let [fore, hind] = self.hips;
        let joints = [mirrored(fore, -1.0), fore, mirrored(hind, -1.0), hind];
        let bends = [-1.0, -1.0, 1.0, 1.0];
        for ((joint, sole), bend) in joints.into_iter().zip(pose.feet).zip(bends) {
            self.push_leg(&mut parts, body, joint, sole, bend);
        }
        let back = Vec3::Y * extent(&Mat4::IDENTITY, self.body.size, Vec3::Y);
        let mouth = self.head.snout.at + Vec3::Z * self.head.snout.size.z * 0.5;
        ArticulatedFrame {
            parts,
            carry_socket: body * Mat4::from_translation(back),
            tool_socket: head * Mat4::from_translation(mouth),
            hat_socket: head * Mat4::from_translation(self.head.hat),
            head_top: head.transform_point3(Vec3::Y * self.head.top),
        }
    }

    fn push_tail(&self, parts: &mut Vec<ArticulatedPart>, body: Mat4, tail: [f32; 2]) {
        let [lift, wag] = tail.map(f32::to_radians);
        let root = body
            * Mat4::from_translation(self.tail.at)
            * Mat4::from_rotation_y(wag)
            * Mat4::from_rotation_x(lift + 0.5);
        let piece = Lump {
            at: Vec3::Z * self.tail.size.z * -0.4,
            size: self.tail.size,
        };
        push(parts, PartSlot::Tail, root, piece);
    }

    fn push_leg(
        &self,
        parts: &mut Vec<ArticulatedPart>,
        body: Mat4,
        joint: Vec3,
        sole: Vec3,
        bend: f32,
    ) {
        let ankle = sole + Vec3::Y * self.foot.at.y;
        let aim = body.inverse().transform_point3(ankle) - joint;
        let (thigh, shin) = (Vec3::NEG_Y * self.thigh, Vec3::NEG_Y * self.shin);
        let [pitch, roll, knee] = reach(thigh, shin, aim, bend);
        let upper = body
            * Mat4::from_translation(joint)
            * Mat4::from_rotation_x(pitch)
            * Mat4::from_rotation_z(roll);
        let lower = upper * Mat4::from_translation(thigh) * Mat4::from_rotation_x(knee);
        for (bone, length, width) in [(upper, self.thigh, 1.25), (lower, self.shin, 1.0)] {
            let width = self.leg_width * width;
            let piece = Lump {
                at: Vec3::NEG_Y * length * 0.5,
                size: Vec3::new(width, length * 1.3, width),
            };
            push(parts, PartSlot::Leg, bone, piece);
        }
        let foot = Lump {
            at: self.foot.at.with_y(0.0),
            size: self.foot.size,
        };
        push(parts, PartSlot::Foot, Mat4::from_translation(ankle), foot);
    }
}
