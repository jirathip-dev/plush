use crate::face::part;
use loom_render::{Mat4, Vec3};
use plushspec::rig::{PlushRigLie, PlushRigPose, PlushRigSkeleton, PlushRigSpec};

use super::{
    ArticulatedFrame, ArticulatedPart, BodyShape, HeadShape, Look, Lump, PartShape, PartSlot,
    frame_mat4,
};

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

pub(super) const fn lump(at: [f32; 3], size: [f32; 3]) -> Lump {
    Lump {
        at: Vec3::from_array(at),
        size: Vec3::from_array(size),
    }
}

pub(super) const HEAD: HeadShape = HeadShape {
    skull: Vec3::new(0.88, 0.80, 0.82),
    snout: lump([0.0, -0.09, 0.35], [0.36, 0.24, 0.24]),
    nose: lump([0.0, -0.04, 0.45], [0.14, 0.10, 0.10]),
    mouth: lump([0.0, -0.17, 0.40], [0.14, 0.10, 0.08]),
    ear: lump([0.34, 0.30, -0.02], [0.28, 0.32, 0.16]),
    ear_inner: lump([0.0, 0.0, 0.05], [0.17, 0.20, 0.09]),
    ear_tilt: 0.24,
    eye: lump([0.18, 0.04, 0.37], [0.11, 0.14, 0.10]),
    brow: lump([0.18, 0.15, 0.38], [0.15, 0.045, 0.06]),
    cheek: lump([0.27, -0.08, 0.33], [0.14, 0.08, 0.07]),
    hat: Vec3::new(0.0, 0.34, -0.02),
    top: 0.62,
};

impl BodyShape {
    /// The proportions [`crate::articulate`] draws on [`standard_rig`].
    #[must_use]
    pub fn standard() -> Self {
        Self {
            rig: standard_rig(),
            head: HEAD,
            torso: lump([0.0, 0.14, 0.0], [0.76, 0.84, 0.68]),
            belly: lump([0.0, 0.10, 0.22], [0.50, 0.56, 0.34]),
            tail: [
                Vec3::ZERO,
                Vec3::ZERO,
                Vec3::new(0.28, 0.26, 0.34),
                Vec3::ZERO,
            ],
            arm: lump([0.0, -0.11, 0.0], [0.22, 0.28, 0.22]),
            paw: lump([0.0, -0.14, 0.02], [0.20, 0.22, 0.22]),
            grip: Vec3::new(0.0, -0.22, 0.08),
            leg: lump([0.0, -0.15, 0.0], [0.24, 0.32, 0.24]),
            foot: lump([0.0, 0.06, 0.07], [0.26, 0.18, 0.38]),
            wing: None,
        }
    }
}

pub(super) fn frame(
    rig: &PlushRigSpec,
    shape: &BodyShape,
    pose: &PlushRigPose,
    look: &Look,
) -> ArticulatedFrame {
    let sk = rig.skeleton(pose, 0.0, 0.0);
    let (hips, head) = (frame_mat4(&sk.hips), frame_mat4(&sk.head));
    let mut parts = Vec::with_capacity(32);
    push_torso(&mut parts, hips, shape, 1.0 + look.idle.breath * 0.025, &sk);
    push_head(&mut parts, head, &shape.head, look);
    push_limbs(&mut parts, shape, &sk);
    if let Some(wing) = shape.wing {
        push_wings(&mut parts, hips, wing, look.wing_spread);
    }
    ArticulatedFrame {
        parts,
        carry_socket: hips * Mat4::from_translation(Vec3::new(0.0, 0.20, 0.56)),
        tool_socket: frame_mat4(&sk.fore[1]) * Mat4::from_translation(shape.grip),
        hat_socket: head * Mat4::from_translation(shape.head.hat),
        head_top: head.transform_point3(Vec3::new(0.0, shape.head.top, 0.0)),
    }
}

pub(super) fn push(parts: &mut Vec<ArticulatedPart>, slot: PartSlot, bone: Mat4, lump: Lump) {
    if lump.size.min_element() > 0.0 {
        parts.push(ArticulatedPart {
            slot,
            shape: match slot {
                PartSlot::Brow => PartShape::RoundedBox,
                _ => PartShape::Ellipsoid,
            },
            local: bone * Mat4::from_translation(lump.at),
            size: lump.size,
        });
    }
}

fn push_torso(
    parts: &mut Vec<ArticulatedPart>,
    hips: Mat4,
    shape: &BodyShape,
    breath: f32,
    sk: &PlushRigSkeleton,
) {
    let mut torso = shape.torso;
    torso.size *= Vec3::new(breath, 1.0, breath);
    push(parts, PartSlot::Torso, hips, torso);
    let mut belly = shape.belly;
    belly.size.x *= breath;
    push(parts, PartSlot::Belly, hips, belly);
    for (&[x, y, z, _], &size) in sk.tail.iter().zip(&shape.tail) {
        let at = Vec3::new(x, y, z);
        push(parts, PartSlot::Tail, Mat4::IDENTITY, Lump { at, size });
    }
}

pub(super) fn push_head(
    parts: &mut Vec<ArticulatedPart>,
    head: Mat4,
    shape: &HeadShape,
    look: &Look,
) {
    let face = look.face.sound();
    let skull = Lump {
        at: Vec3::ZERO,
        size: shape.skull,
    };
    push(parts, PartSlot::Head, head, skull);
    push(parts, PartSlot::Snout, head, shape.snout);
    push(parts, PartSlot::Nose, head, shape.nose);
    let mut mouth = shape.mouth;
    mouth.size *= face.open;
    push(parts, PartSlot::Mouth, head, mouth);
    for right in [false, true] {
        let side = if right { 1.0 } else { -1.0 };
        let mut eye = shape.eye;
        eye.size.y *= face.eye_height(right, look.idle.blink).max(0.14);
        let turned = |lump: Lump, turn: f32| {
            head * Mat4::from_translation(mirrored(lump.at, side))
                * Mat4::from_rotation_z(side * turn)
        };
        let on = |lump: Lump| Lump {
            at: Vec3::ZERO,
            ..lump
        };
        let mut ear = shape.ear;
        ear.at.y += look.ear_bounce * 0.6;
        let ear_bone = turned(ear, -shape.ear_tilt);
        push(parts, PartSlot::EarOuter, ear_bone, on(ear));
        push(parts, PartSlot::EarInner, ear_bone, shape.ear_inner);
        push(parts, PartSlot::Eye, turned(eye, 0.0), on(eye));
        let turn = face.brow_turn(right);
        let brow = shape.posed_brow(face.brow_lift(right), turn);
        let brow_bone = turned(brow, turn);
        push(parts, PartSlot::Brow, brow_bone, on(brow));
        let cheek_bone = turned(shape.cheek, 0.0);
        push(parts, PartSlot::Cheek, cheek_bone, on(shape.cheek));
    }
}

pub(super) fn mirrored(at: Vec3, side: f32) -> Vec3 {
    at.with_x(side * at.x)
}

fn push_limbs(parts: &mut Vec<ArticulatedPart>, shape: &BodyShape, sk: &PlushRigSkeleton) {
    for (arm, fore) in sk.arm.iter().zip(&sk.fore) {
        push(parts, PartSlot::Arm, frame_mat4(arm), shape.arm);
        push(parts, PartSlot::Paw, frame_mat4(fore), shape.paw);
    }
    for (leg, shoe) in sk.leg.iter().zip(&sk.shoe) {
        push(parts, PartSlot::Leg, frame_mat4(leg), shape.leg);
        push(parts, PartSlot::Foot, frame_mat4(shoe), shape.foot);
    }
}

fn push_wings(parts: &mut Vec<ArticulatedPart>, hips: Mat4, wing: Lump, spread: f32) {
    let spread = part(spread);
    for side in [-1.0_f32, 1.0] {
        let root = hips
            * Mat4::from_translation(mirrored(wing.at, side))
            * Mat4::from_rotation_z(side * (0.15 + 1.75 * spread));
        let half = Vec3::new(0.0, wing.size.y * -0.3, 0.0);
        let inner = Lump {
            at: half,
            size: wing.size * Vec3::new(0.8, 0.6, 1.0),
        };
        push(parts, PartSlot::Wing, root, inner);
        let tip = root
            * Mat4::from_translation(half * 1.6)
            * Mat4::from_rotation_z(side * (2.5 - 2.85 * spread));
        push(parts, PartSlot::Wing, tip, inner);
    }
}

#[cfg(test)]
mod tests {
    #[cfg(not(target_family = "wasm"))]
    mod property_standard;
}
