use loom_render::Vec3;

use super::bone::Bone;
use super::piece::Piece;
use super::{Pattern, on_skull};
use crate::stuff::Stuff;

/// A beak whose lower half opens with the face's `open` control.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beak {
    /// Width at the root, height and length.
    pub size: Vec3,
    pub drop: f32,
    pub stuff: Stuff,
}

impl Pattern {
    /// Sews a beak on, in place of a nose and mouth.
    #[must_use]
    pub fn beak(mut self, beak: &Beak) -> Self {
        let skull = self.skull();
        let [wide, high, long] = beak.size.to_array();
        let front = on_skull(skull, 0.0, -beak.drop, skull.z * 0.5);
        let root = Vec3::new(0.0, -beak.drop, front.z - long * 0.28);
        let (round, flat) = (wide * 0.5, high * 0.80 / wide.max(1e-3));
        let half = |bone, at: Vec3, tilt: f32, reach: f32, share: f32| {
            let to = Vec3::Y * long * reach;
            Piece::bar(bone, at, to, [round * share, round * 0.30])
                .turned(Vec3::new(90.0 + tilt, 0.0, 0.0))
                .flat(flat * share)
                .loose(beak.stuff)
        };
        self.jaw = root - Vec3::Y * high * 0.12;
        self.pieces.extend([
            half(Bone::Head, root + Vec3::Y * high * 0.12, 9.0, 1.12, 1.0),
            half(Bone::Jaw, Vec3::NEG_Y * high * 0.06, 1.0, 0.92, 0.80),
        ]);
        self.face.mouth = None;
        self.face.nose = None;
        self
    }
}
