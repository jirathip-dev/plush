use loom_render::Vec3;

use super::net::Tri;
use crate::count::slot;

pub(super) fn spread(at: &[Vec3], tris: &[Tri], from: &[bool], most: f32) -> Vec<f32> {
    let start = from
        .iter()
        .map(|own| if *own { 0.0 } else { f32::INFINITY });
    let mut far: Vec<f32> = start.collect();
    let mut nearer = true;
    while std::mem::take(&mut nearer) {
        for [a, b, c] in tris.iter().map(|tri| tri.map(slot)) {
            for (from, to) in [(a, b), (b, c), (c, a), (b, a), (c, b), (a, c)] {
                let ends = at.get(from).zip(at.get(to)).zip(far.get(from));
                let by = ends.map_or(f32::INFINITY, |((p, q), far)| far + p.distance(*q));
                if let Some(old) = far.get_mut(to).filter(|old| by < **old && by <= most) {
                    *old = by;
                    nearer = true;
                }
            }
        }
    }
    far
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Under {
    pub(super) cloth: bool,
    pub(super) close: Vec<usize>,
}

pub(super) fn held(at: &[Vec3], tris: &[Tri], under: &[Under], hem: f32) -> Vec<bool> {
    let most = under.iter().flat_map(|own| &own.close).max();
    let garments = 0..most.map_or(0, |most| most + 1);
    let worn = garments.map(|garment| {
        let own = at.iter().zip(under);
        let own = own.filter(|(_, own)| own.close.contains(&garment));
        own.map(|(p, _)| *p).collect()
    });
    let worn: Vec<Vec<Vec3>> = worn.collect();
    let bare = at.iter().zip(under).map(|(p, own)| (p, !own.cloth));
    let gaps = bare
        .clone()
        .map(|(p, bare)| bare && between(*p, &worn, hem));
    let gaps: Vec<bool> = gaps.collect();
    let meant = bare.zip(&gaps).map(|((_, bare), gap)| bare && !gap);
    let meant: Vec<bool> = meant.collect();
    let far = spread(at, tris, &meant, hem);
    let held = far.into_iter().zip(gaps);
    held.map(|(far, gap)| gap || far.is_infinite()).collect()
}

fn between(p: Vec3, worn: &[Vec<Vec3>], hem: f32) -> bool {
    let nearest = |all: &Vec<Vec3>| {
        let ways = all.iter().map(|at| *at - p);
        let nearest = ways.min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));
        nearest.filter(|way| way.length() <= hem)
    };
    let ways: Vec<Vec3> = worn.iter().filter_map(nearest).collect();
    ways.iter().any(|a| ways.iter().any(|b| a.dot(*b) < 0.0))
}
