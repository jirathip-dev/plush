use loom_render::Vec3;

use super::Pattern;
use super::bone::Bone;
use super::patch::{Area, Edge, Patch};
use super::piece::Piece;
use crate::count::float;
use crate::stuff::Stuff;

/// A tail that grows back from the body and bends up or down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tail {
    pub length: f32,
    /// The radius at the root, the middle and the end.
    pub round: [f32; 3],
    /// How far it curls up along its length, in degrees; under 0 it hangs.
    pub curl: f32,
    /// Its thickness as a share of its width: under 1 a paddle.
    pub flat: f32,
    pub tip: Option<Stuff>,
}

impl Default for Tail {
    fn default() -> Self {
        Self {
            length: 0.13,
            round: [0.08, 0.09, 0.08],
            curl: 20.0,
            flat: 1.0,
            tip: None,
        }
    }
}

impl Pattern {
    /// Sews a tail on.
    #[must_use]
    pub fn tail(mut self, tail: &Tail) -> Self {
        const PARTS: usize = 5;
        let [root, middle, end] = tail.round;
        let round = |t: f32| {
            let (a, b) = (
                root + (middle - root) * 2.0 * t,
                middle + (end - middle) * (2.0 * t - 1.0),
            );
            if t < 0.5 { a } else { b }
        };
        let step = tail.length / float(PARTS);
        let mut at = Vec3::ZERO;
        let mut points = vec![at];
        for i in 0..PARTS {
            let turn = (tail.curl * float(i) / float(PARTS)).to_radians();
            let on = Vec3::new(0.0, turn.sin(), -turn.cos()) * step;
            let ends = [
                round(float(i) / float(PARTS)),
                round(float(i + 1) / float(PARTS)),
            ];
            let piece = Piece::bar(Bone::Tail, at, on, ends);
            self.pieces
                .push(Piece { flat: 1.0, ..piece }.blend(if i == 0 { 0.06 } else { 0.03 }));
            at += on;
            points.push(at);
        }
        if tail.flat < 1.0 {
            let long = tail.length * 0.95;
            let paddle = Vec3::new(middle * 2.6, middle * 2.0 * tail.flat, long);
            let place = points.get(3).copied().unwrap_or(at);
            self.pieces
                .push(Piece::ball(Bone::Tail, place, paddle).blend(0.03));
        }
        let mut told = points.iter().skip(1);
        for slot in &mut self.rig.tail {
            if let Some(point) = told.next() {
                *slot = [point.x, point.y, point.z, middle];
            }
        }
        if let Some(stuff) = tail.tip {
            let size = Vec3::splat(tail.length * 0.75);
            let area = Area::Both(
                Box::new(Area::Blob {
                    bone: Bone::Tail,
                    at,
                    size,
                }),
                Box::new(Area::Bone(Bone::Tail)),
            );
            self.patches.push(Patch {
                area,
                stuff,
                edge: Edge::Cut,
            });
        }
        self
    }
}
