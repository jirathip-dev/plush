use loom_render::{Skin, Vec3};

use super::made::{Made, Prop};
use crate::count::float;
use crate::doll::Doll;
use crate::needle::goods::Goods;
use crate::needle::kit::{Bead, Kit};
use crate::stuff::Stuff;

const MADE: Made = Made {
    name: "kite shield",
    sew: kite,
    flattens: None,
    sits: None,
};

impl Prop {
    /// A kite shield with a cross, on the left forearm.
    #[must_use]
    pub const fn kite_shield(stuff: Stuff, trim: Stuff) -> Self {
        Self::of(&MADE, stuff, trim)
    }
}

fn kite(doll: &Doll, goods: &mut Goods, prop: &Prop, size: f32, near: bool) {
    let (stand, own) = super::made::guard(doll);
    let high = 0.47 * size * doll.field.unit;
    let wide = |t: f32| {
        let top = (1.0 - (1.0 - (t / 0.16).min(1.0)).powi(2)).max(0.0).sqrt();
        high * 0.40 * top.max(0.55) * (1.0 - ((t - 0.25) / 0.75).max(0.0).powf(1.7))
    };
    let (rows, columns) = if near { (14, 10) } else { (6, 4) };
    let point = |i: usize, j: usize, side: f32| {
        let (t, x) = (
            float(j) / float(rows),
            float(i) / float(columns) * 2.0 - 1.0,
        );
        let half = wide(t);
        let crown = (1.0 - x * x) * 0.05 * high * (1.0 - t).max(0.05).sqrt();
        let arch = high * 0.10 * (1.0 - x * x) * (1.0 - t / 0.16).max(0.0);
        let at = Vec3::new(
            x * half,
            high * (0.42 - t) + arch,
            crown + 0.012 * high * side - 0.16 * half * x * x,
        );
        let normal = Vec3::new(x * 0.55, 0.0, 1.0) * side;
        (stand.place(at.x, at.y, at.z), stand.towards(normal))
    };
    let mut kit = Kit {
        goods,
        stuff: prop.stuff,
        nap: 0.0,
    };
    for side in [1.0, -1.0] {
        let sheet: Vec<Vec<(Vec3, Vec3)>> = (0..=rows)
            .map(|j| (0..=columns).map(|i| point(i, j, side)).collect())
            .collect();
        kit.cloth(&sheet, own);
    }
    let edge = |i: usize, j: usize| point(i, j, 0.0).0;
    let round: Vec<Vec3> = (0..columns)
        .map(|i| edge(i, 0))
        .chain((0..rows).map(|j| edge(columns, j)))
        .chain((1..=rows).rev().map(|j| edge(0, j)))
        .collect();
    kit.stuff = prop.trim;
    let bead = |at: Vec3| Bead {
        at,
        up: stand.out,
        round: 0.024 * high,
        skin: own,
    };
    let beads: Vec<Bead> = round.into_iter().map(bead).collect();
    kit.tube(&beads, if near { 6 } else { 3 }, true);
    cross(doll, &mut kit, (rows, columns), &point, own);
}

fn cross(
    doll: &Doll,
    kit: &mut Kit,
    (rows, columns): (usize, usize),
    point: &impl Fn(usize, usize, f32) -> (Vec3, Vec3),
    own: Skin,
) {
    let half = 0.020 * doll.field.unit;
    let strip = |places: Vec<(Vec3, Vec3)>, aside: Vec3| -> Vec<Vec<(Vec3, Vec3)>> {
        let lift = 0.006 * doll.field.unit;
        let edge = |by: f32, sink: f32| {
            let place = |&(at, normal): &(Vec3, Vec3)| {
                let n = normal.normalize_or(Vec3::Z);
                (at + aside * (by * half) + n * (lift * sink), n)
            };
            places.iter().map(place).collect()
        };
        vec![
            edge(-1.0, -0.4),
            edge(-0.8, 1.0),
            edge(0.8, 1.0),
            edge(1.0, -0.4),
        ]
    };
    let down: Vec<_> = (0..=rows).map(|j| point(columns / 2, j, 1.0)).collect();
    let over: Vec<_> = (0..=columns).map(|i| point(i, rows / 3, 1.0)).collect();
    let ends = |line: &[(Vec3, Vec3)]| {
        let (first, last) = (line.first(), line.last());
        first
            .zip(last)
            .map_or(Vec3::X, |(a, b)| (b.0 - a.0).normalize_or(Vec3::X))
    };
    let (along_down, along_over) = (ends(&down), ends(&over));
    kit.cloth(&strip(down, along_over), own);
    kit.cloth(&strip(over, along_down), own);
}

#[cfg(test)]
mod tests {
    use super::super::made::made;
    use super::*;
    use crate::stuff::Fabric;

    #[test]
    fn it_is_on_the_left() {
        let metal = Fabric::METAL.dyed([0.5; 3]);
        let goods = made(&Prop::kite_shield(metal, metal));
        let mesh = goods.by.values().next();
        let all = mesh.map_or(&[][..], |mesh| &mesh.vertices);
        assert!(!all.is_empty() && all.iter().all(|v| v.at[0] < 0.1));
    }
}
