use loom_render::Vec3;

use super::bone::Bone;
use super::patch::{Area, Edge, Patch};
use super::piece::Piece;
use super::{Pattern, on_skull};
use crate::stuff::Stuff;

/// A snout standing out of the face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Snout {
    pub size: Vec3,
    /// How far under the head's middle it sits.
    pub drop: f32,
    /// How far of its length stands out of the head, 0 to 1.
    pub out: f32,
    pub stuff: Option<Stuff>,
}

impl Default for Snout {
    fn default() -> Self {
        Self {
            size: Vec3::new(0.36, 0.26, 0.26),
            drop: 0.08,
            out: 0.62,
            stuff: None,
        }
    }
}

impl Pattern {
    /// Sews a snout on.
    #[must_use]
    pub fn snout(mut self, snout: &Snout) -> Self {
        let skull = self.skull();
        let front = on_skull(skull, 0.0, -snout.drop, skull.z * 0.5).z;
        let at = Vec3::new(0.0, -snout.drop, front + snout.size.z * (snout.out - 0.5));
        self.pieces
            .push(Piece::ball(Bone::Head, at, snout.size).blend(0.07));
        if let Some(stuff) = snout.stuff {
            let area = Area::Blob {
                bone: Bone::Head,
                at: at + Vec3::Z * snout.size.z * 0.25,
                size: snout.size * Vec3::new(1.12, 1.16, 1.3),
            };
            self.patches.push(Patch {
                area,
                stuff,
                edge: Edge::Soft(0.03),
            });
        }
        self
    }
}
