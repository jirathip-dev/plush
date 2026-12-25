use loom_render::{Mat4, Vec3};

use super::Pattern;
use super::bone::Bone;
use super::piece::{Form, Piece};
use crate::stuff::Stuff;

/// A hard antenna on the head: a thin stem with a round knob on its end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Antenna {
    /// From the head to the middle of the knob.
    pub length: f32,
    /// The radius of the stem and of the knob.
    pub round: [f32; 2],
    /// How far from the crown it sits, in degrees round the head. Over 0 it is a pair, at 0 one on the crown, and under 0 one on the left alone.
    pub spread: f32,
    /// How far it leans out from upright, in degrees: away from the head on either side, and to the right from the crown.
    pub lean: f32,
    /// How far back from the face it sits, a share of the head's depth.
    pub back: f32,
    pub stuff: Stuff,
}

impl Pattern {
    /// Fixes an antenna on the head.
    #[must_use]
    pub fn antenna(mut self, antenna: &Antenna) -> Self {
        let skull = self.skull();
        let (side, up) = antenna.spread.to_radians().sin_cos();
        let out = Vec3::new(side, up, -antenna.back).normalize_or(Vec3::Y);
        let form = self.head().map_or(Form::Ball(skull), |head| head.form);
        let root = out * edge(form, out, skull.length());
        let lean = antenna.lean.to_radians();
        let lean = Mat4::from_rotation_z(if side < 0.0 { lean } else { -lean });
        let [from, end] = antenna.round;
        let to = lean.transform_vector3(Vec3::Y * antenna.length);
        let pin = Form::Pin { to, from, end };
        self.pieces
            .push(Piece::new(Bone::Head, root, pin).loose(antenna.stuff));
        self
    }
}

fn edge(form: Form, out: Vec3, most: f32) -> f32 {
    let halved = (0..20).fold([0.0, most], |[low, high], _| {
        let middle = f32::midpoint(low, high);
        if form.distance(out * middle) < 0.0 {
            [middle, high]
        } else {
            [low, middle]
        }
    });
    halved[0]
}
