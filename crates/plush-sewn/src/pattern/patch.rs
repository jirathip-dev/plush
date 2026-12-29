use loom_render::Vec3;

use super::Pattern;
use super::bone::Bone;
use crate::stuff::{Fabric, Stuff};

/// Where a patch lies on the rest body. A blob is mirrored as a piece is: right of the middle it has a twin, left of it none.
#[derive(Clone, Debug, PartialEq)]
pub enum Area {
    Bone(Bone),
    Blob {
        bone: Bone,
        at: Vec3,
        size: Vec3,
    },
    Stripes {
        bone: Bone,
        along: Vec3,
        gap: f32,
        share: f32,
    },
    Spots {
        bone: Bone,
        gap: f32,
        share: f32,
    },
    Both(Box<Area>, Box<Area>),
    Less(Box<Area>, Box<Area>),
}

/// How a patch meets what is under it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edge {
    Soft(f32),
    Cut,
    Sewn([f32; 3]),
}

/// A coloured or differently made area. A later patch lies over an earlier one.
#[derive(Clone, Debug, PartialEq)]
pub struct Patch {
    pub area: Area,
    pub stuff: Stuff,
    pub edge: Edge,
}

impl Patch {
    pub(super) const fn blob(bone: Bone, [at, size]: [Vec3; 2], stuff: Stuff, edge: Edge) -> Self {
        let area = Area::Blob { bone, at, size };
        Self { area, stuff, edge }
    }

    /// The belly in its own cloth, `wide` and `high` as shares of the body.
    #[must_use]
    pub fn belly(pattern: &Pattern, stuff: Stuff, [wide, high]: [f32; 2], edge: Edge) -> Self {
        let (at, size) = pattern.torso(Vec3::splat(0.5));
        let at = at + Vec3::new(0.0, -0.04 * size.y, size.z * 0.5);
        let size = size * Vec3::new(wide, high, 0.8);
        Self::blob(Bone::Hips, [at, size], stuff, edge)
    }

    /// Everything sewn to `bone`: a sock, a mitten, a hood of another colour.
    #[must_use]
    pub fn whole(bone: Bone, stuff: Stuff, edge: Edge) -> Self {
        Self {
            area: Area::Bone(bone),
            stuff,
            edge,
        }
    }

    /// A mask across the eyes, `size` a share of the head, off the middle to give each eye its own.
    #[must_use]
    pub fn mask(pattern: &Pattern, colour: [f32; 3], aside: f32, size: [f32; 2]) -> Self {
        let skull = pattern.skull();
        let eye = pattern.face.eye.at;
        let [wide, high] = size;
        let at = Vec3::new(aside * skull.x, eye.y, skull.z * 0.42);
        let size = Vec3::new(wide * skull.x, high * skull.y, skull.z * 0.9);
        let stuff = Fabric::FELT.dyed(colour);
        Self::blob(Bone::Head, [at, size], stuff, Edge::Soft(0.02))
    }

    /// A stripe from the brow over the crown and down the back of the head.
    #[must_use]
    pub fn blaze(pattern: &Pattern, colour: [f32; 3], wide: f32) -> Self {
        let skull = pattern.skull();
        let at = Vec3::new(0.0, skull.y * 0.34, 0.0);
        let size = Vec3::new(wide * skull.x, skull.y * 0.95, skull.z * 1.6);
        let stuff = Fabric::FELT.dyed(colour);
        Self::blob(Bone::Head, [at, size], stuff, Edge::Soft(0.018))
    }
}
