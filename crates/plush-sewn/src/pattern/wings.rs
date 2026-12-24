use loom_render::Vec3;

use super::Pattern;
use super::bone::Bone;
use super::patch::{Area, Edge, Patch};
use super::piece::Piece;
use crate::count::float;
use crate::stuff::Stuff;

/// Wings of flat feathers, opened by the look's `wing_spread`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wings {
    /// From the root to the tip when open.
    pub span: f32,
    pub chord: f32,
    pub thick: f32,
    /// How many feathers hang along it.
    pub feathers: u8,
    pub stuff: Stuff,
}

impl Pattern {
    /// Sews a pair of wings on the back.
    #[must_use]
    pub fn wings(mut self, wings: &Wings) -> Self {
        let thick = wings.thick * 0.5;
        let half = wings.span * 0.5;
        self.wing_fold = half;
        let count = usize::from(wings.feathers.clamp(2, 12));
        let wide = wings.span / float(count);
        let bar = |bone, at, to: Vec3, ends: [f32; 2]| {
            let flat = (thick / ends[0].max(1e-3)).min(1.0);
            Piece::bar(bone, at, to, ends).flat(flat).blend(0.02)
        };
        let round = wings.chord * 0.30;
        let lead = Vec3::NEG_X * round * 0.6;
        let down = Vec3::NEG_Y;
        let root = bar(Bone::Wing, lead, down * half, [round, round * 0.9]);
        let tip = bar(
            Bone::Tip,
            lead,
            down * half * 0.72,
            [round * 0.9, round * 0.6],
        );
        self.pieces.extend([root.blend(0.05), tip]);
        for i in 0..count {
            let t = (float(i) + 0.5) / float(count);
            let far = wings.span * (0.06 + 0.88 * t);
            let (bone, at) = if far < half {
                (Bone::Wing, far)
            } else {
                (Bone::Tip, far - half)
            };
            let turn = (20.0 + 62.0 * (1.0 - t)).to_radians();
            let long = wings.chord * (0.55 + 0.40 * t);
            let to = Vec3::new(-turn.sin(), -turn.cos(), 0.0) * long;
            let feather = bar(bone, down * at + lead, to, [wide * 0.50, wide * 0.56]);
            self.pieces.push(feather.blend(0.010));
        }
        for bone in [Bone::Wing, Bone::Tip] {
            let area = Area::Bone(bone);
            self.patches.push(Patch {
                area,
                stuff: wings.stuff,
                edge: Edge::Cut,
            });
        }
        self
    }
}
