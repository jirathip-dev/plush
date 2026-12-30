use std::ops::Range;
use std::sync::Arc;
use std::sync::LazyLock;

use loom_render::Vec3;
use plush_loom::{Control, Face, Gaze, Sides};
use plush_sewn::{Pattern, Sewn};

use super::solid::Solid;
use super::{faced, idle};
use crate::baked;
use crate::toys;

const FACE: Range<u8> = 77..109;

pub const CONTROLS: [Control; 8] = [
    Control::Gaze,
    Control::Blink,
    Control::Wide,
    Control::Squint,
    Control::Raise,
    Control::Knit,
    Control::Open,
    Control::Smile,
];

/// A toy that acts: its face's triangles, and the rest of it.
pub struct Acted {
    pub name: &'static str,
    pub pattern: Pattern,
    pub sewn: Arc<Sewn>,
    pub face: Solid,
    pub body: Solid,
}

/// Every example toy, baked once for all these tests.
pub static CAST: LazyLock<Vec<Acted>> = LazyLock::new(|| {
    let cast = toys::all().into_iter();
    cast.map(|(name, pattern)| Acted::of(name, &pattern))
        .collect()
});

/// How much of a corner's weight lies on `joints`.
pub fn pulled(solid: &Solid, corner: usize, joints: &Range<u8>) -> f32 {
    solid.skins.get(corner).map_or(0.0, |skin| {
        let own = skin.joints.iter().zip(skin.weights);
        own.filter(|(joint, _)| joints.contains(joint))
            .map(|(_, weight)| weight)
            .sum()
    })
}

impl Acted {
    pub fn of(name: &'static str, pattern: &Pattern) -> Self {
        let sewn = baked::bare(pattern);
        let all = Solid::of(sewn.meshes(true), |_| true);
        let of_face = |i: &usize| pulled(&all, *i, &FACE) > 0.0;
        let (face, body) = all
            .tris
            .iter()
            .partition::<Vec<_>, _>(|tri| tri.iter().any(of_face));
        Self {
            name,
            pattern: pattern.clone(),
            face: all.only(face),
            body: all.only(body),
            sewn,
        }
    }

    pub fn shows(&self, face: Face) -> Vec<Vec3> {
        shown(&self.sewn, &self.face, face)
    }

    /// How far each corner of the face goes from rest, as a share of the toy's height.
    pub fn moved(&self, face: Face) -> Vec<f32> {
        let (rest, now) = (self.shows(Face::default()), self.shows(face));
        apart(&rest, &now, self.sewn.height())
    }
}

pub fn shown(sewn: &Sewn, solid: &Solid, face: Face) -> Vec<Vec3> {
    solid.posed(&sewn.palette(&idle(), &faced(face))).at
}

pub fn apart(was: &[Vec3], now: &[Vec3], tall: f32) -> Vec<f32> {
    let pairs = was.iter().zip(now);
    pairs.map(|(a, b)| a.distance(*b) / tall).collect()
}

pub fn most(moved: &[f32]) -> f32 {
    moved.iter().copied().fold(0.0, f32::max)
}

/// A face that moves one control and nothing else.
pub fn only(control: Control, amount: Sides) -> Face {
    let mut face = Face::default();
    match control {
        Control::Gaze => {
            face.gaze = Gaze {
                at: Vec3::new(30.0, 6.0, 20.0),
                pull: amount.right,
            };
        }
        Control::Blink => face.blink = amount,
        Control::Wide => face.wide = amount,
        Control::Squint => face.squint = amount,
        Control::Raise => face.raise = amount,
        Control::Knit => face.knit = amount,
        Control::Open => face.open = amount.right,
        Control::Smile => face.smile = amount,
    }
    face
}
