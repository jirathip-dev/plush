mod antenna;
mod beak;
mod bone;
mod build;
mod ears;
mod hair;
mod human;
mod marks;
mod patch;
mod piece;
mod reach;
mod shape;
mod snout;
mod spines;
mod tail;
mod wings;

pub use antenna::Antenna;
pub use beak::Beak;
pub use bone::Bone;
pub use build::Build;
pub use ears::Ears;
pub use hair::Hair;
pub use human::Human;
pub use marks::{BlushMark, BrowMark, EyeKind, EyeMark, FaceMarks, MouthMark, NoseMark};
pub use patch::{Area, Edge, Patch};
pub use piece::{Form, Piece};
pub use reach::Reach;
pub use snout::Snout;
pub use spines::Spines;
pub use tail::Tail;
pub use wings::Wings;

use loom_render::Vec3;
use plushspec::rig::PlushRigSpec;

use crate::count::{finite, place};
use crate::stuff::Stuff;

/// A whole toy as plain data: its rig, the pieces on it, what they are made of and its face.
#[derive(Clone, Debug, PartialEq)]
pub struct Pattern {
    pub rig: PlushRigSpec,
    pub pieces: Vec<Piece>,
    pub stuff: Stuff,
    pub patches: Vec<Patch>,
    /// Thread sewn along the joints where limbs and head meet the body.
    pub seams: Option<[f32; 3]>,
    pub face: FaceMarks,
    /// The right ear's root on the head bone, which ear pieces are placed from.
    pub ear: Vec3,
    /// The lower beak's hinge on the head bone.
    pub jaw: Vec3,
    /// The right wing's root on the hips bone, and how far along it the tip folds.
    pub wing: Vec3,
    pub wing_fold: f32,
    /// How far folded wings stand off the body, in radians.
    pub wing_out: f32,
    pub hair: Option<Hair>,
    /// How heavy the toy walks: 0 hops, 1 plods.
    pub weight: f32,
}

impl Pattern {
    #[must_use]
    pub fn with(mut self, pieces: impl IntoIterator<Item = Piece>) -> Self {
        self.pieces.extend(pieces);
        self
    }

    #[must_use]
    pub fn patched(mut self, patches: impl IntoIterator<Item = Patch>) -> Self {
        self.patches.extend(patches);
        self
    }

    #[must_use]
    pub fn sewn(mut self, thread: [f32; 3]) -> Self {
        self.seams = Some(thread);
        self
    }

    #[must_use]
    pub fn faced(mut self, face: FaceMarks) -> Self {
        self.face = face;
        self
    }

    pub(crate) fn cleaned(&self) -> Self {
        Self {
            face: self.face.sound(),
            ear: place(self.ear),
            jaw: place(self.jaw),
            wing: place(self.wing),
            wing_fold: finite(self.wing_fold, 0.0),
            wing_out: finite(self.wing_out, 0.0),
            ..self.clone()
        }
    }

    pub(crate) fn head(&self) -> Option<&Piece> {
        let whole = |piece: &&Piece| piece.bone == Bone::Head && !piece.hollow && piece.sound();
        self.pieces.iter().find(whole)
    }

    fn torso(&self, other: Vec3) -> (Vec3, Vec3) {
        let body = self.pieces.iter().find(|piece| piece.bone == Bone::Hips);
        match body.map(|piece| (piece.at, piece.form)) {
            Some((at, Form::Ball(size) | Form::Block { size, .. })) => (at, size),
            _ => (Vec3::ZERO, other),
        }
    }

    pub(crate) fn skull(&self) -> Vec3 {
        match self.head().map(|piece| piece.form) {
            Some(Form::Ball(size) | Form::Block { size, .. }) => size,
            Some(Form::Bar { to, from, end } | Form::Pin { to, from, end }) => {
                to.abs() + Vec3::splat(2.0 * from.max(end))
            }
            None => Vec3::splat(0.5),
        }
    }
}

pub(crate) fn on_skull(skull: Vec3, side: f32, up: f32, ahead: f32) -> Vec3 {
    let dir = Vec3::new(side, up, ahead).normalize_or(Vec3::Y);
    let half = skull * 0.5;
    dir / (dir / half).length()
}
