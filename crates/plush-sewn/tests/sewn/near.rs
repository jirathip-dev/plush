use std::collections::BTreeMap;

use loom_render::{Skin, Vec3};

use super::solid::Solid;

type Cell = [u32; 3];

/// The triangles of a solid by where their middles lie, to find those near a point.
pub struct Near(BTreeMap<Cell, Vec<[Vec3; 3]>>);

fn cell(p: Vec3, aside: Vec3) -> Cell {
    let at = (p * 10.0).floor() + aside + Vec3::ZERO;
    at.to_array().map(f32::to_bits)
}

impl Near {
    pub fn of(solid: &Solid) -> Self {
        let mut by: BTreeMap<Cell, Vec<[Vec3; 3]>> = BTreeMap::new();
        for tri in &solid.tris {
            let corners = solid.corners(tri);
            let middle = (corners[0] + corners[1] + corners[2]) / 3.0;
            by.entry(cell(middle, Vec3::ZERO))
                .or_default()
                .push(corners);
        }
        Self(by)
    }

    /// Whether `is` holds for any triangle in the cells round `p`.
    pub fn any(&self, p: Vec3, is: impl Fn(&[Vec3; 3]) -> bool) -> bool {
        let aside = [-1.0_f32, 0.0, 1.0];
        let round = aside
            .iter()
            .flat_map(|x| aside.iter().map(move |y| (*x, *y)))
            .flat_map(|(x, y)| aside.iter().map(move |z| cell(p, Vec3::new(x, y, *z))));
        round.filter_map(|cell| self.0.get(&cell)).flatten().any(is)
    }
}

/// A vertex by its part and its skin, where it was and where it is.
pub type Went = ((u32, Skin), Vec3, Vec3);

/// How far the nearest of `skin`, sorted by where it was along x, was from a vertex, and how far it is.
pub fn nearest_of_sorted(skin: &[&Went], (_, was, is): &Went) -> Option<(f32, f32)> {
    let (left, right) = skin.split_at(skin.partition_point(|own| own.1.x < was.x));
    let mut best: Option<(f32, f32)> = None;
    let mut look = |(_, a, to): &Went| {
        let ends = best.is_some_and(|(off, _)| (a.x - was.x).abs() > off);
        if !ends && best.is_none_or(|(off, _)| a.distance(*was) < off) {
            best = Some((a.distance(*was), to.distance(*is)));
        }
        !ends
    };
    let _ = left.iter().rev().all(|own| look(own));
    let _ = right.iter().all(|own| look(own));
    best
}
