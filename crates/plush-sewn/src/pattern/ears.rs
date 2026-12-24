use loom_render::Vec3;

use super::bone::Bone;
use super::patch::{Area, Edge, Patch};
use super::piece::Piece;
use super::{Pattern, on_skull};
use crate::stuff::Stuff;

/// A pair of ears.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ears {
    /// Width, height and thickness.
    pub size: Vec3,
    /// How far from the crown each sits, in degrees round the head, and how far it leans out from there.
    pub spread: f32,
    pub lean: f32,
    /// How far back from the face it sits, a share of the head's depth.
    pub back: f32,
    /// 0 is round, 1 pointed.
    pub point: f32,
    /// How far the upper half folds over, in degrees.
    pub fold: f32,
    pub inner: Option<Stuff>,
}

impl Default for Ears {
    fn default() -> Self {
        Self {
            size: Vec3::new(0.21, 0.21, 0.09),
            spread: 42.0,
            lean: 24.0,
            back: 0.05,
            point: 0.0,
            fold: 0.0,
            inner: None,
        }
    }
}

impl Pattern {
    /// Sews a pair of ears on.
    #[must_use]
    pub fn ears(mut self, ears: &Ears) -> Self {
        let skull = self.skull();
        let (side, up) = ears.spread.to_radians().sin_cos();
        let root = on_skull(skull, side, up, -ears.back);
        self.ear = root * 0.90;
        let [wide, high, thick] = ears.size.to_array();
        let round = wide * 0.5;
        let end = round * (1.0 - 0.86 * ears.point.clamp(0.0, 1.0));
        let flat = (thick / wide.max(1e-3)).min(1.0);
        let turn = Vec3::new(0.0, 0.0, -ears.lean);
        let bone = |at: Vec3| {
            let turned = loom_render::Mat4::from_rotation_z(turn.z.to_radians());
            turned.transform_vector3(at)
        };
        let leaf = ears.fold == 0.0 && ears.point > 0.0 && high > wide * 1.6;
        let end = if leaf { end * 0.72 } else { end };
        let half = (high - round * 0.4 - end) * if ears.fold == 0.0 { 1.0 } else { 0.55 };
        let start = Vec3::Y * round * 0.4;
        let mid = start + Vec3::Y * half;
        let bar = |at: Vec3, long: f32, ends: [f32; 2]| {
            let bar = Piece::bar(Bone::Ear, bone(at), Vec3::Y * long, ends);
            bar.turned(turn).flat(flat).blend(0.045)
        };
        if leaf {
            let wide = half * 0.42;
            let ends = [round * 0.70, round];
            self.pieces.push(bar(start, wide, ends));
            let above = start + Vec3::Y * wide;
            self.pieces.push(bar(above, half - wide, [round, end]));
        } else {
            let least = if ears.fold == 0.0 { 0.0 } else { round * 0.8 };
            self.pieces
                .push(bar(start, half, [round * 0.92, end.max(least)]));
        }
        if ears.fold != 0.0 {
            let over = turn + Vec3::X * ears.fold;
            let rest = Vec3::Y * (high * 0.5);
            let tip = Piece::bar(Bone::Ear, bone(mid), rest, [round * 0.8, end]);
            self.pieces.push(tip.turned(over).flat(flat).blend(0.03));
        }
        self.hollow(ears, turn, bone(Vec3::Y));
        self
    }

    fn hollow(&mut self, ears: &Ears, turn: Vec3, up: Vec3) {
        let [wide, high, thick] = ears.size.to_array();
        let middle = |deep: f32| up * (high * 0.46) + Vec3::Z * (thick * deep);
        let cup = Vec3::new(wide * 0.62, high * 0.78, thick * 0.75);
        self.pieces.push(
            Piece::ball(Bone::Ear, middle(0.62), cup)
                .turned(turn)
                .blend(0.02)
                .hollow(),
        );
        if let Some(stuff) = ears.inner {
            let round = Vec3::new(wide * 0.66, high * 0.86, thick * 1.3);
            let area = Area::Blob {
                bone: Bone::Ear,
                at: middle(0.66),
                size: round,
            };
            self.patches.push(Patch {
                area,
                stuff,
                edge: Edge::Cut,
            });
        }
    }
}
