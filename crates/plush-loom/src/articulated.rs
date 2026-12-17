use loom_render::{Mat4, Vec3};
use plushspec::rig::{Frame, PlushRigLie, PlushRigPose, PlushRigSkeleton, PlushRigSpec};

use crate::{Expression, Idle};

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

/// Neutral articulated rig proportions suitable for game workers when no custom JSON is loaded.
#[must_use]
pub fn standard_rig() -> PlushRigSpec {
    PlushRigSpec {
        hips: [0.0, 0.56, 0.0],
        head: [0.0, 0.58, 0.04],
        shoulder: [0.36, 0.24, 0.04],
        arm_root: [0.0, -0.04, 0.0],
        hip_joint: [0.19, 0.38, 0.02],
        knee: [0.0, -0.18, 0.02],
        ankle: [0.0, -0.16, 0.0],
        tail_root: [0.0, -0.06, -0.34],
        upper_arm: 0.22,
        forearm: 0.20,
        tail: [
            [0.0, 0.0, -0.04, 0.16],
            [0.0, 0.04, -0.16, 0.14],
            [0.0, 0.08, -0.26, 0.12],
            [0.0, 0.12, -0.34, 0.10],
        ],
        lie: PlushRigLie {
            offset: [0.0, 0.25, 0.0],
            roll: 90.0,
        },
        marks: std::collections::BTreeMap::new(),
        bound: Vec::new(),
    }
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
    let mut parts = Vec::with_capacity(28);
    let hips = frame_mat4(&sk.hips);
    let head = frame_mat4(&sk.head);
    let breath = 1.0 + idle.breath * 0.025;

    push_torso(&mut parts, hips, breath, &sk);
    push_head(&mut parts, head, expression, idle.blink, ear_bounce);
    push_limbs(&mut parts, &sk);

    let carry_socket = hips * Mat4::from_translation(Vec3::new(0.0, 0.20, 0.56));
    let tool_socket = frame_mat4(&sk.fore[1]) * Mat4::from_translation(Vec3::new(0.0, -0.22, 0.08));
    let hat_socket = head * Mat4::from_translation(Vec3::new(0.0, 0.34, -0.02));
    let head_top = head.transform_point3(Vec3::new(0.0, 0.62, 0.0));

    ArticulatedFrame {
        parts,
        carry_socket,
        tool_socket,
        hat_socket,
        head_top,
    }
}

fn push_torso(parts: &mut Vec<ArticulatedPart>, hips: Mat4, breath: f32, sk: &PlushRigSkeleton) {
    parts.push(ArticulatedPart {
        slot: PartSlot::Torso,
        shape: PartShape::Ellipsoid,
        local: hips * Mat4::from_translation(Vec3::new(0.0, 0.14, 0.0)),
        size: Vec3::new(0.76 * breath, 0.84, 0.68 * breath),
    });
    parts.push(ArticulatedPart {
        slot: PartSlot::Belly,
        shape: PartShape::Ellipsoid,
        local: hips * Mat4::from_translation(Vec3::new(0.0, 0.10, 0.22)),
        size: Vec3::new(0.50 * breath, 0.56, 0.34),
    });
    if let Some(tip) = sk.tail.get(2) {
        parts.push(ArticulatedPart {
            slot: PartSlot::Tail,
            shape: PartShape::Ellipsoid,
            local: Mat4::from_translation(Vec3::new(tip[0], tip[1], tip[2])),
            size: Vec3::new(0.28, 0.26, 0.34),
        });
    }
}

fn push_head(
    parts: &mut Vec<ArticulatedPart>,
    head: Mat4,
    expression: Expression,
    blink: f32,
    ear_bounce: f32,
) {
    let (eye_h_scale, brow_tilt, mouth_open) = expression.face_shape();
    let eye_open = (eye_h_scale * (1.0 - 0.88 * blink.clamp(0.0, 1.0))).max(0.14);
    parts.push(ArticulatedPart {
        slot: PartSlot::Head,
        shape: PartShape::Ellipsoid,
        local: head,
        size: Vec3::new(0.88, 0.80, 0.82),
    });
    parts.push(ArticulatedPart {
        slot: PartSlot::Snout,
        shape: PartShape::Ellipsoid,
        local: head * Mat4::from_translation(Vec3::new(0.0, -0.09, 0.35)),
        size: Vec3::new(0.36, 0.24, 0.24),
    });
    parts.push(ArticulatedPart {
        slot: PartSlot::Nose,
        shape: PartShape::Ellipsoid,
        local: head * Mat4::from_translation(Vec3::new(0.0, -0.04, 0.45)),
        size: Vec3::new(0.14, 0.10, 0.10),
    });
    if mouth_open {
        parts.push(ArticulatedPart {
            slot: PartSlot::Mouth,
            shape: PartShape::Ellipsoid,
            local: head * Mat4::from_translation(Vec3::new(0.0, -0.17, 0.40)),
            size: Vec3::new(0.14, 0.10, 0.08),
        });
    }
    push_face_pair(parts, head, eye_open, brow_tilt, ear_bounce);
}

fn push_face_pair(
    parts: &mut Vec<ArticulatedPart>,
    head: Mat4,
    eye_open: f32,
    brow_tilt: f32,
    ear_bounce: f32,
) {
    for side in [-1.0_f32, 1.0] {
        let ear_m = head
            * Mat4::from_translation(Vec3::new(side * 0.34, 0.30 + ear_bounce * 0.6, -0.02))
            * Mat4::from_rotation_z(-side * 0.24);
        parts.push(ArticulatedPart {
            slot: PartSlot::EarOuter,
            shape: PartShape::Ellipsoid,
            local: ear_m,
            size: Vec3::new(0.28, 0.32, 0.16),
        });
        parts.push(ArticulatedPart {
            slot: PartSlot::EarInner,
            shape: PartShape::Ellipsoid,
            local: ear_m * Mat4::from_translation(Vec3::new(0.0, 0.0, 0.05)),
            size: Vec3::new(0.17, 0.20, 0.09),
        });
        parts.push(ArticulatedPart {
            slot: PartSlot::Eye,
            shape: PartShape::Ellipsoid,
            local: head * Mat4::from_translation(Vec3::new(side * 0.18, 0.04, 0.37)),
            size: Vec3::new(0.11, 0.14 * eye_open, 0.10),
        });
        parts.push(ArticulatedPart {
            slot: PartSlot::Brow,
            shape: PartShape::RoundedBox,
            local: head
                * Mat4::from_translation(Vec3::new(side * 0.18, 0.15, 0.38))
                * Mat4::from_rotation_z(side * brow_tilt),
            size: Vec3::new(0.15, 0.045, 0.06),
        });
        parts.push(ArticulatedPart {
            slot: PartSlot::Cheek,
            shape: PartShape::Ellipsoid,
            local: head * Mat4::from_translation(Vec3::new(side * 0.27, -0.08, 0.33)),
            size: Vec3::new(0.14, 0.08, 0.07),
        });
    }
}

fn push_limbs(parts: &mut Vec<ArticulatedPart>, sk: &PlushRigSkeleton) {
    for (arm_f, fore_f) in sk.arm.iter().zip(&sk.fore) {
        let arm = frame_mat4(arm_f);
        let fore = frame_mat4(fore_f);
        parts.push(ArticulatedPart {
            slot: PartSlot::Arm,
            shape: PartShape::Ellipsoid,
            local: arm * Mat4::from_translation(Vec3::new(0.0, -0.11, 0.0)),
            size: Vec3::new(0.22, 0.28, 0.22),
        });
        parts.push(ArticulatedPart {
            slot: PartSlot::Paw,
            shape: PartShape::Ellipsoid,
            local: fore * Mat4::from_translation(Vec3::new(0.0, -0.14, 0.02)),
            size: Vec3::new(0.20, 0.22, 0.22),
        });
    }
    for (leg_f, shoe_f) in sk.leg.iter().zip(&sk.shoe) {
        let leg = frame_mat4(leg_f);
        let shoe = frame_mat4(shoe_f);
        parts.push(ArticulatedPart {
            slot: PartSlot::Leg,
            shape: PartShape::Ellipsoid,
            local: leg * Mat4::from_translation(Vec3::new(0.0, -0.15, 0.0)),
            size: Vec3::new(0.24, 0.32, 0.24),
        });
        parts.push(ArticulatedPart {
            slot: PartSlot::Foot,
            shape: PartShape::Ellipsoid,
            local: shoe * Mat4::from_translation(Vec3::new(0.0, 0.06, 0.07)),
            size: Vec3::new(0.26, 0.18, 0.38),
        });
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
