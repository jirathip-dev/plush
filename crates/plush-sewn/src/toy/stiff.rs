use std::collections::BTreeMap;

use loom_render::Vec3;

use super::dent::Grip;
use crate::count::{float, step};
use crate::form::field::{Field, slope};
use crate::needle::goods::SewnMesh;

const SEATED: f32 = 0.010;
const HOLDS: [f32; 2] = [0.015, 0.040];

#[derive(Clone, Debug, Default)]
pub(super) struct Stiff {
    pub(super) seat: Vec<Vec3>,
    pub(super) middle: Vec3,
    pub(super) out: Vec3,
    far: f32,
    holds: [f32; 2],
}

impl Stiff {
    pub(super) fn all(meshes: &[SewnMesh], field: &Field) -> Vec<Self> {
        let mut places: BTreeMap<u32, Vec<(Vec3, f32)>> = BTreeMap::new();
        for mesh in meshes {
            let own = mesh.vertices.iter().zip(&mesh.parts);
            for (vertex, part) in own.filter(|(_, part)| **part > 0) {
                let at = Vec3::from(vertex.at);
                let all = places.entry(*part).or_default();
                all.push((at, field.distance(at)));
            }
        }
        let last = places.keys().next_back().copied().unwrap_or(0);
        let own = |part: u32| {
            let places = places.get(&part);
            places.map_or_else(Self::default, |places| Self::new(places, field))
        };
        (1..=last).map(own).collect()
    }

    fn new(places: &[(Vec3, f32)], field: &Field) -> Self {
        let nearest = places.iter().map(|(_, off)| off.abs());
        let nearest = nearest.fold(f32::INFINITY, f32::min) + SEATED * field.unit;
        let near = places.iter().filter(|(_, off)| off.abs() <= nearest);
        let out = |at: Vec3| slope(at, 0.01 * field.unit, |p| field.distance(p));
        let mut seat: Vec<Vec3> = near.map(|&(at, off)| at - out(at) * off).collect();
        seat.sort_by_key(|at| at.to_array().map(f32::to_bits));
        seat.dedup();
        let middle = seat.iter().sum::<Vec3>() / float(seat.len().max(1));
        Self {
            middle,
            out: out(middle),
            far: seat
                .iter()
                .map(|at| at.distance(middle))
                .fold(0.0, f32::max),
            holds: HOLDS.map(|far| far * field.unit),
            seat,
        }
    }

    fn share(&self, at: Vec3) -> f32 {
        let [whole, none] = self.holds;
        if at.distance(self.middle) >= self.far + none {
            return 0.0;
        }
        let off = self.seat.iter().map(|own| own.distance(at));
        1.0 - step(whole, none, off.fold(none, f32::min))
    }

    pub(super) fn grip(parts: &[Self], at: Vec3) -> Grip {
        let own = parts.iter().map(|part| part.share(at)).enumerate();
        let mut grip: Grip = own.filter(|(_, share)| *share > 0.0).collect();
        let sum = grip.iter().map(|(_, share)| share).sum::<f32>().max(1.0);
        for (_, share) in &mut grip {
            *share /= sum;
        }
        grip
    }
}
