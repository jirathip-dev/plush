use loom_render::Vec3;

use super::bone::Bone;
use crate::stuff::Stuff;

/// The solid a piece is stuffed to. A pin is a stem of the radius `from` with a round knob of the radius `end`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Form {
    Ball(Vec3),
    Bar { to: Vec3, from: f32, end: f32 },
    Block { size: Vec3, round: f32 },
    Pin { to: Vec3, from: f32, end: f32 },
}

/// One stuffed piece on a bone, blended into what it touches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub bone: Bone,
    pub at: Vec3,
    /// Turns about x, y and z in degrees, x last.
    pub turn: Vec3,
    pub form: Form,
    /// How thick the form is front to back, a share of its own: under 1 is an ear, a wing or a fin.
    pub flat: f32,
    /// The radius of the soft joint to the pieces before it.
    pub blend: f32,
    /// Whether the piece is also sewn, mirrored, to the left.
    pub pair: bool,
    /// Whether the piece is cut out of the body and not added.
    pub hollow: bool,
    /// Whether the piece is sewn on by itself and not stuffed with the body, as spines, tufts and beaks are.
    pub loose: bool,
    /// What a loose piece is made of, if not of the body's own cloth.
    pub stuff: Option<Stuff>,
}

impl Piece {
    /// A piece at `at` on `bone`; off the centre line or on a paired bone it has a mirrored twin.
    #[must_use]
    pub fn new(bone: Bone, at: Vec3, form: Form) -> Self {
        Self {
            bone,
            at,
            turn: Vec3::ZERO,
            form,
            flat: 1.0,
            blend: 0.05,
            pair: bone.paired() || at.x > 1e-4,
            hollow: false,
            loose: false,
            stuff: None,
        }
    }

    #[must_use]
    pub fn ball(bone: Bone, at: Vec3, size: Vec3) -> Self {
        Self::new(bone, at, Form::Ball(size))
    }

    #[must_use]
    pub fn bar(bone: Bone, at: Vec3, to: Vec3, [from, end]: [f32; 2]) -> Self {
        Self::new(bone, at, Form::Bar { to, from, end })
    }

    #[must_use]
    pub fn turned(self, turn: Vec3) -> Self {
        Self { turn, ..self }
    }

    #[must_use]
    pub fn flat(self, flat: f32) -> Self {
        Self { flat, ..self }
    }

    #[must_use]
    pub fn blend(self, blend: f32) -> Self {
        Self { blend, ..self }
    }

    /// The piece cut out of the body: a dimple, or the cup of an ear.
    #[must_use]
    pub fn hollow(self) -> Self {
        Self {
            hollow: true,
            ..self
        }
    }

    /// The piece sewn on by itself, in its own cloth.
    #[must_use]
    pub fn loose(self, stuff: Stuff) -> Self {
        Self {
            loose: true,
            stuff: Some(stuff),
            ..self
        }
    }
}
