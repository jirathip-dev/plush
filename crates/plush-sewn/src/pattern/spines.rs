use loom_render::Vec3;

use super::bone::Bone;
use super::patch::{Edge, Patch};
use super::piece::Piece;
use super::{Pattern, on_skull};
use crate::count::float;
use crate::stuff::Stuff;

/// Soft felt spines over the back and the back of the head.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spines {
    pub length: f32,
    pub round: f32,
    /// How many stand on the back, and how many on the head.
    pub count: [u8; 2],
    pub stuff: Stuff,
}

impl Pattern {
    /// Covers the back and the back of the head with spines.
    #[must_use]
    pub fn spines(mut self, spines: &Spines) -> Self {
        let skull = self.skull();
        let (middle, torso) = self.torso(skull);
        let [back, head] = spines.count;
        for (bone, at, size, count) in [
            (Bone::Hips, middle, torso, back),
            (Bone::Head, Vec3::ZERO, skull, head),
        ] {
            for i in 0..usize::from(count) {
                let t = (float(i) + 0.5) / f32::from(count);
                let turn = float(i) * 2.399_963;
                let low = (1.0 - t * 1.05).max(-0.2);
                let wide = (1.0 - low * low).max(0.0).sqrt();
                let dir = Vec3::new(wide * turn.sin().abs(), wide * turn.cos(), -low);
                let dir = if bone == Bone::Head {
                    (dir + Vec3::Y * 0.45).normalize_or(Vec3::Y)
                } else {
                    dir
                };
                let root = at + on_skull(size, dir.x, dir.y, dir.z);
                let lean = (dir + Vec3::NEG_Y * 0.35).normalize_or(Vec3::NEG_Z);
                let ends = [spines.round, spines.round * 0.34];
                let mut piece = Piece::bar(bone, root * 0.985, lean * spines.length, ends);
                piece.pair = true;
                self.pieces.push(piece.blend(0.018).loose(spines.stuff));
            }
        }
        for (bone, at, size) in [(Bone::Hips, middle, torso), (Bone::Head, Vec3::ZERO, skull)] {
            let half = size * Vec3::new(1.35, 1.35, 1.3);
            let place = at - Vec3::Z * size.z * 0.5 + Vec3::Y * size.y * 0.12;
            let patch = Patch::blob(bone, [place, half], spines.stuff, Edge::Soft(0.03));
            self.patches.push(patch);
        }
        self
    }
}
