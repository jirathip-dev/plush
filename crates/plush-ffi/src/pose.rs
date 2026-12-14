use crate::records::{Vec2, Vec3};
use plushspec::PlushRigPose;

#[expect(
    clippy::struct_excessive_bools,
    reason = "a pose's four flags, as BODY.md §2 names them"
)]
/// One pose of the rig in degrees (BODY.md §2).
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Pose {
    pub label: String,
    pub view: f32,
    pub y: f32,
    pub lean: f32,
    pub roll: f32,
    pub splay: f32,
    pub head: Vec3,
    pub arm_l: Vec2,
    pub arm_r: Vec2,
    pub leg_l: Vec2,
    pub leg_r: Vec2,
    pub ankle_l: f32,
    pub ankle_r: f32,
    pub tail: f32,
    pub elbow_l: f32,
    pub elbow_r: f32,
    pub knee_l: f32,
    pub knee_r: f32,
    pub squash: f32,
    pub eyes: String,
    pub tongue: bool,
    pub mouth: bool,
    pub chalky: bool,
    pub lie: bool,
}

macro_rules! pose_fields {
    ($build:ident) => {
        $build!(
            label, view, y, lean, roll, splay, head, arm_l, arm_r, leg_l, leg_r, ankle_l, ankle_r,
            tail, elbow_l, elbow_r, knee_l, knee_r, squash, eyes
        )
    };
}

impl From<PlushRigPose> for Pose {
    #[allow(
        clippy::useless_conversion,
        reason = "one field list serves both directions"
    )]
    fn from(p: PlushRigPose) -> Self {
        macro_rules! build {
            ($($f:ident),*) => {
                Self {
                    $($f: p.$f.into(),)*
                    tongue: p.tongue.0,
                    mouth: p.mouth.0,
                    chalky: p.chalky.0,
                    lie: p.lie.0,
                }
            };
        }
        pose_fields!(build)
    }
}

impl From<Pose> for PlushRigPose {
    #[allow(
        clippy::useless_conversion,
        reason = "one field list serves both directions"
    )]
    fn from(p: Pose) -> Self {
        macro_rules! build {
            ($($f:ident),*) => {
                Self { $($f: p.$f.into(),)* ..Self::default() }
            };
        }
        let mut out = pose_fields!(build);
        out.tongue.0 = p.tongue;
        out.mouth.0 = p.mouth;
        out.chalky.0 = p.chalky;
        out.lie.0 = p.lie;
        out
    }
}
