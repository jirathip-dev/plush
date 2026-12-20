use loom_render::{Mat4, Vec3};
use plushspec::rig::{PlushRigLie, PlushRigSkeleton, PlushRigSpec};

use super::{ArticulatedPart, PartShape, PartSlot, frame_mat4};
use crate::Expression;

#[derive(Clone, Copy)]
pub(super) struct Face {
    pub(super) expression: Expression,
    pub(super) blink: f32,
    pub(super) ear_bounce: f32,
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

pub(super) fn sockets(sk: &PlushRigSkeleton) -> (Mat4, Mat4, Mat4, Vec3) {
    let hips = frame_mat4(&sk.hips);
    let head = frame_mat4(&sk.head);
    (
        hips * Mat4::from_translation(Vec3::new(0.0, 0.20, 0.56)),
        frame_mat4(&sk.fore[1]) * Mat4::from_translation(Vec3::new(0.0, -0.22, 0.08)),
        head * Mat4::from_translation(Vec3::new(0.0, 0.34, -0.02)),
        head.transform_point3(Vec3::new(0.0, 0.62, 0.0)),
    )
}

pub(super) fn parts(sk: &PlushRigSkeleton, breath: f32, face: Face) -> Vec<ArticulatedPart> {
    let mut parts = Vec::with_capacity(28);
    push_torso(&mut parts, frame_mat4(&sk.hips), breath, sk);
    push_head(
        &mut parts,
        frame_mat4(&sk.head),
        face.expression,
        face.blink,
        face.ear_bounce,
    );
    push_limbs(&mut parts, sk);
    parts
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
