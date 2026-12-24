use loom_render::{Mat4, Vec3};
use plushspec::rig::{PlushRigPose, PlushRigSpec};

use super::{ArticulatedFrame, standard};
use crate::{Face, Idle};

/// One rounded piece: its centre on its bone and its full size. A zero size draws nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lump {
    pub at: Vec3,
    pub size: Vec3,
}

/// A head's pieces about the head bone. Paired pieces give the right side and mirror to the left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeadShape {
    pub skull: Vec3,
    pub snout: Lump,
    pub nose: Lump,
    pub mouth: Lump,
    pub ear: Lump,
    pub ear_inner: Lump,
    pub ear_tilt: f32,
    pub eye: Lump,
    pub brow: Lump,
    pub cheek: Lump,
    pub hat: Vec3,
    pub top: f32,
}

/// A biped's rig and the pieces on its bones; `tail` sizes the rig's tail points, `wing` is chord, span, thickness.
#[derive(Clone, Debug, PartialEq)]
pub struct BodyShape {
    pub rig: PlushRigSpec,
    pub head: HeadShape,
    pub torso: Lump,
    pub belly: Lump,
    pub tail: [Vec3; 4],
    pub arm: Lump,
    pub paw: Lump,
    pub grip: Vec3,
    pub leg: Lump,
    pub foot: Lump,
    pub wing: Option<Lump>,
}

/// What a frame shows over its pose: the face, idle life, ear bounce and wing spread in [0, 1].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub face: Face,
    pub idle: Idle,
    pub ear_bounce: f32,
    pub wing_spread: f32,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            face: Face::default(),
            idle: Idle {
                breath: 0.0,
                blink: 0.0,
                sway: 0.0,
            },
            ear_bounce: 0.0,
            wing_spread: 0.0,
        }
    }
}

impl BodyShape {
    /// Poses every piece of this shape. The standard shape draws what [`crate::articulate`] draws.
    #[must_use]
    pub fn articulate(&self, pose: &PlushRigPose, look: &Look) -> ArticulatedFrame {
        standard::frame(&self.rig, self, pose, look)
    }

    /// The same shape with wings of chord, span and thickness `size` on its back.
    #[must_use]
    pub fn winged(mut self, size: Vec3) -> Self {
        let back = self.torso.at.z - self.torso.size.z * 0.42;
        let at = Vec3::new(
            self.torso.size.x * 0.2,
            self.torso.at.y + self.torso.size.y * 0.24,
            back,
        );
        self.wing = Some(Lump { at, size });
        self
    }
}

pub(crate) fn extent(local: &Mat4, size: Vec3, axis: Vec3) -> f32 {
    let along = local.transpose().transform_vector3(axis);
    (along * size * 0.5).length()
}
