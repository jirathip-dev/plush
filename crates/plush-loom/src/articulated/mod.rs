mod standard;

use loom_render::{Mat4, Vec3};
use plushspec::rig::{Frame, PlushRigPose, PlushRigSpec};

use crate::{Expression, Idle};

pub use standard::standard_rig;

/// Primitive shape class for each articulated figure part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartShape {
    RoundedBox,
    Ellipsoid,
}

/// Semantic body slot for colouring and role styling of articulated plush models.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartSlot {
    Torso,
    Belly,
    Head,
    EarOuter,
    EarInner,
    Snout,
    Nose,
    Eye,
    Brow,
    Cheek,
    Mouth,
    Arm,
    Paw,
    Leg,
    Foot,
    Tail,
}

/// One posed articulated part ready for instanced rendering.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArticulatedPart {
    pub slot: PartSlot,
    pub shape: PartShape,
    pub local: Mat4,
    pub size: Vec3,
}

/// Complete posed articulated character plus accessory attachment sockets.
#[derive(Clone, Debug, PartialEq)]
pub struct ArticulatedFrame {
    pub parts: Vec<ArticulatedPart>,
    pub carry_socket: Mat4,
    pub tool_socket: Mat4,
    pub hat_socket: Mat4,
    pub head_top: Vec3,
}

/// Converts a `plushspec::rig::Frame` to a `loom_render::Mat4`.
#[must_use]
pub fn frame_mat4(frame: &Frame) -> Mat4 {
    let r = frame.rotation;
    let s = frame.s;
    Mat4::from_cols_array(&[
        r[0][0] * s,
        r[1][0] * s,
        r[2][0] * s,
        0.0,
        r[0][1] * s,
        r[1][1] * s,
        r[2][1] * s,
        0.0,
        r[0][2] * s,
        r[1][2] * s,
        r[2][2] * s,
        0.0,
        frame.origin[0],
        frame.origin[1],
        frame.origin[2],
        1.0,
    ])
}

/// Evaluates an articulated plush character from its rig, pose, expression and idle life.
#[must_use]
pub fn articulate(
    rig: &PlushRigSpec,
    pose: &PlushRigPose,
    expression: Expression,
    idle: Idle,
    ear_bounce: f32,
) -> ArticulatedFrame {
    let sk = rig.skeleton(pose, 0.0, 0.0);
    let face = standard::Face {
        expression,
        blink: idle.blink,
        ear_bounce,
    };
    let (carry_socket, tool_socket, hat_socket, head_top) = standard::sockets(&sk);
    ArticulatedFrame {
        parts: standard::parts(&sk, 1.0 + idle.breath * 0.025, face),
        carry_socket,
        tool_socket,
        hat_socket,
        head_top,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Activity, activity_pose};

    #[test]
    fn articulated_frame_populates_all_limbs_and_sockets() {
        let rig = standard_rig();
        let pose = activity_pose(Activity::Work, Expression::Focused, 0.4);
        let idle = Idle::sample(1.2, 0.1);
        let frame = articulate(&rig, &pose, Expression::Focused, idle, 0.04);
        assert!(frame.parts.len() >= 20);
        assert!(frame.head_top.y > 1.2);
        assert!(frame.carry_socket.is_finite());
        assert!(frame.tool_socket.is_finite());
    }
}
