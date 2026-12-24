use std::collections::BTreeMap;

use loom_render::Vec3;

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
