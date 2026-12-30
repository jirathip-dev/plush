use loom_render::{Mat4, Vec2, Vec3};
use plushspec::rig::{PlushRigPose, PlushRigSpec};

use super::{ArticulatedFrame, standard};
use crate::{Face, Idle};

const FRONT: f32 = 0.2;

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
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    pub face: Face,
    pub idle: Idle,
    pub ear_bounce: f32,
    pub wing_spread: f32,
}

impl BodyShape {
    /// How long the straight leg is, seen from the side: thigh and shin.
    #[must_use]
    pub fn leg_length(&self) -> f32 {
        let long = |[_, y, z]: [f32; 3]| y.hypot(z);
        long(self.rig.knee) + long(self.rig.ankle)
    }
}

impl HeadShape {
    pub(super) fn posed_brow(&self, lift: f32, turn: f32) -> Lump {
        let half = self.skull * 0.5;
        let aside = self.brow.at.x / half.x;
        let crown = half.y * (1.0 - aside * aside - FRONT).max(0.0).sqrt();
        let mut brow = self.brow;
        let set = brow.at.y;
        brow.at.y = (set + self.skull.y * lift).min(crown.max(set));
        let back = self.under(brow, turn) - self.under(self.brow, 0.0);
        if back.is_finite() {
            brow.at.z += back;
        }
        brow
    }

    fn under(&self, brow: Lump, turn: f32) -> f32 {
        let half = self.skull * 0.5;
        let corners = [(-0.5, -0.5), (-0.5, 0.5), (0.5, -0.5), (0.5, 0.5)];
        let deep = corners.map(|(x, y)| {
            let corner = Vec2::from_angle(turn).rotate(Vec2::new(x, y) * brow.size.truncate());
            let on = (brow.at.truncate() + corner) / half.truncate();
            half.z * (1.0 - on.length_squared()).max(0.0).sqrt()
        });
        deep.into_iter().fold(0.0, f32::max)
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

#[cfg(test)]
mod tests {
    #[cfg(not(target_family = "wasm"))]
    mod property_shape;
}
