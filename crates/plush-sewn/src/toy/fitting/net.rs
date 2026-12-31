use loom_render::{Mat4, Skin, Vec3};

use crate::count::{cell, slot};
use crate::form::joints::motion;
use crate::form::weigh::pulls;
use crate::toy::probe::met;

const PACK: usize = 12;
const CELLS: f32 = 24.0;

pub(super) type Tri = [u32; 3];

#[derive(Clone, Debug, Default)]
pub(super) struct Skinned {
    pub(super) at: Vec<Vec3>,
    pub(super) skins: Vec<Skin>,
    pub(super) tris: Vec<Tri>,
}

impl Skinned {
    pub(super) fn posed(&self, palette: &[Mat4]) -> Vec<Vec3> {
        let own = |(p, skin): (&Vec3, &Skin)| {
            let pulls = pulls(skin).map(|(joint, share)| motion(palette, joint) * share);
            pulls.sum::<Mat4>().transform_point3(*p)
        };
        self.at.iter().zip(&self.skins).map(own).collect()
    }
}

pub(super) fn normals(at: &[Vec3], tris: &[Tri]) -> Vec<Vec3> {
    let mut all = vec![Vec3::ZERO; at.len()];
    for tri in tris {
        let [a, b, c] = tri.map(|corner| at.get(slot(corner)).copied().unwrap_or_default());
        for corner in tri {
            if let Some(sum) = all.get_mut(slot(*corner)) {
                *sum += (b - a).cross(c - a);
            }
        }
    }
    let long = |sum: Vec3| sum.normalize_or(Vec3::Y);
    all.into_iter().map(long).collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Hit {
    pub(super) tri: usize,
    pub(super) far: f32,
    pub(super) faces: Vec3,
}

#[derive(Clone, Debug)]
pub(super) struct Net(Vec<Pack>);

#[derive(Clone, Debug)]
struct Pack {
    middle: Vec3,
    round: f32,
    tris: Vec<(usize, [Vec3; 3])>,
}

impl Pack {
    fn new(tris: &[(usize, [Vec3; 3])]) -> Self {
        let corners = || tris.iter().flat_map(|(_, corners)| corners);
        let start = [Vec3::INFINITY, Vec3::NEG_INFINITY];
        let [low, high] = corners().fold(start, |[low, high], p| [low.min(*p), high.max(*p)]);
        let middle = low.midpoint(high);
        let far = corners().map(|p| p.distance(middle));
        Self {
            middle,
            round: far.fold(0.0, f32::max) * 1.001,
            tris: tris.to_vec(),
        }
    }

    fn near(&self, [from, way]: [Vec3; 2], reach: f32) -> bool {
        let along = (self.middle - from).dot(way).clamp(0.0, reach);
        self.middle.distance(from + way * along) <= self.round
    }
}

impl Net {
    pub(super) fn new(at: &[Vec3], tris: &[Tri]) -> Self {
        let place = |corner: u32| at.get(slot(corner)).copied().unwrap_or(Vec3::NAN);
        let all = tris.iter().map(|tri| tri.map(place)).enumerate();
        let mut all: Vec<_> = all.collect();
        let start = [Vec3::INFINITY, Vec3::NEG_INFINITY];
        let ends = at.iter();
        let [low, high] = ends.fold(start, |[low, high], p| [low.min(*p), high.max(*p)]);
        let wide = (high - low).max_element().max(f32::MIN_POSITIVE) / CELLS;
        all.sort_by_cached_key(|(_, [a, b, c])| {
            let middle = ((*a + *b + *c) / 3.0 - low) / wide;
            middle.to_array().map(cell)
        });
        Self(all.chunks(PACK).map(Pack::new).collect())
    }

    pub(super) fn met(&self, ray: [Vec3; 2], reach: f32) -> impl Iterator<Item = Hit> {
        let near = self.0.iter().filter(move |pack| pack.near(ray, reach));
        let tris = near.flat_map(|pack| &pack.tris);
        tris.filter_map(move |(tri, corners)| {
            let (far, _) = met(*corners, ray).filter(|(far, _)| *far <= reach)?;
            let [a, b, c] = *corners;
            let faces = (b - a).cross(c - a).normalize_or_zero();
            Some(Hit {
                tri: *tri,
                far,
                faces,
            })
        })
    }
}
