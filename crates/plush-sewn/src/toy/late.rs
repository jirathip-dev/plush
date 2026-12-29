use loom_render::{Mat4, Vec3};
use plushspec::{PlushRigPose, SoftLate};

use super::Sewn;
use crate::form::joints::Frames;
use crate::pattern::Bone;
use plush_loom::Look;

/// Where a posed toy's ears and tail are joined on, and how they are turned there: frames for a host's own springs to hang from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loose {
    pub ear_l: Mat4,
    pub ear_r: Mat4,
    pub tail: Mat4,
}

const ROUNDED: f32 = 1e-6;
const LOOSE: [(Bone, bool); 3] = [(Bone::Ear, false), (Bone::Ear, true), (Bone::Tail, false)];

impl Loose {
    /// How late they are when a simulation has them turned as `now`: the left ear, the right one and the tail. One turned as the pose has it, but for the rounding of its matrix, is not late at all.
    #[must_use]
    pub fn late(&self, now: [Mat4; 3]) -> SoftLate {
        let still = SoftLate::default();
        let [left, right, behind] = now;
        let off = |was: Mat4, now: Mat4, still: [f32; 4]| {
            let (_, turn, _) = (was.inverse() * now).to_scale_rotation_translation();
            if turn.xyz().abs().max_element() <= ROUNDED {
                return still;
            }
            turn.normalize().to_array()
        };
        SoftLate {
            ear_l: off(self.ear_l, left, still.ear_l),
            ear_r: off(self.ear_r, right, still.ear_r),
            tail: off(self.tail, behind, still.tail),
        }
    }
}

impl Sewn {
    /// Where the ears and tail are in `pose`, in the toy's own space, before anything makes them late.
    #[must_use]
    pub fn loose(&self, pose: &PlushRigPose, look: &Look) -> Loose {
        let frames = Frames::of(&self.doll.pattern, pose, look);
        let [ear_l, ear_r, tail] = LOOSE.map(|(bone, right)| frames.bone(bone, right));
        Loose { ear_l, ear_r, tail }
    }
}

fn turning([x, y, z, w]: [f32; 4]) -> Mat4 {
    let axis = Vec3::new(x, y, z);
    let long = axis.length_squared() + w * w;
    let turn = |way: Vec3| {
        let aside = axis.cross(way) * w + axis.cross(axis.cross(way));
        (way + aside * (2.0 / long)).extend(0.0)
    };
    let [x, y, z] = [Vec3::X, Vec3::Y, Vec3::Z].map(turn);
    Mat4::from_cols(x, y, z, Vec3::ZERO.extend(1.0))
}

pub(super) fn turned(frames: &mut Frames, late: &SoftLate) {
    if late.is_still() {
        return;
    }
    let turns = [late.ear_l, late.ear_r, late.tail].map(turning);
    for ((bone, right), turn) in LOOSE.into_iter().zip(turns) {
        frames.turn(bone, right, turn);
    }
}
