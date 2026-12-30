use std::collections::BTreeMap;

use loom_render::{Mat4, Skin, Vec3};
use plush_sewn::{Fabric, SewnMesh};

/// Triangles of a finished toy joined where they touch, so that its pieces can be told apart.
#[derive(Clone, Debug, Default)]
pub struct Solid {
    pub at: Vec<Vec3>,
    pub skins: Vec<Skin>,
    pub tris: Vec<[usize; 3]>,
}

impl Solid {
    pub fn of(meshes: &[SewnMesh], keep: impl Fn(Fabric) -> bool) -> Self {
        let mut solid = Self::default();
        let mut known = BTreeMap::new();
        for mesh in meshes.iter().filter(|mesh| keep(mesh.fabric)) {
            let mut own = Vec::with_capacity(mesh.vertices.len());
            for (vertex, skin) in mesh.vertices.iter().zip(&mesh.skins) {
                let key = vertex.at.map(f32::to_bits);
                own.push(*known.entry(key).or_insert_with(|| {
                    solid.at.push(Vec3::from(vertex.at));
                    solid.skins.push(*skin);
                    solid.at.len() - 1
                }));
            }
            let corner = |i: &u32| usize::try_from(*i).ok().and_then(|i| own.get(i)).copied();
            for tri in mesh.indices.chunks(3) {
                if let [Some(a), Some(b), Some(c)] = [0, 1, 2].map(|i| tri.get(i).and_then(corner))
                {
                    solid.tris.push([a, b, c]);
                }
            }
        }
        solid
    }

    /// The triangles whose every corner has a colour that `is` holds for, whatever mesh they are in.
    pub fn dyed(meshes: &[SewnMesh], is: impl Fn([u8; 4]) -> bool) -> Self {
        let mut meshes = meshes.to_vec();
        for mesh in &mut meshes {
            let own = |i: &u32| {
                let slot = usize::try_from(*i).ok();
                let vertex = slot.and_then(|slot| mesh.vertices.get(slot));
                vertex.is_some_and(|vertex| is(vertex.colour))
            };
            let tris = mesh.indices.chunks(3).filter(|tri| tri.iter().all(own));
            mesh.indices = tris.flatten().copied().collect();
        }
        let all = Self::of(&meshes, |_| true);
        all.only(all.tris.clone())
    }

    /// Its separate pieces, the one with the most triangles first.
    pub fn pieces(&self) -> Vec<Self> {
        let mut root: Vec<usize> = (0..self.at.len()).collect();
        for [a, b, c] in &self.tris {
            for other in [b, c] {
                let (from, to) = (top(&root, *a), top(&root, *other));
                if let Some(slot) = root.get_mut(from.max(to)) {
                    *slot = from.min(to);
                }
            }
        }
        let mut by: BTreeMap<usize, Vec<[usize; 3]>> = BTreeMap::new();
        for tri in &self.tris {
            by.entry(top(&root, tri[0])).or_default().push(*tri);
        }
        let mut all: Vec<Self> = by.into_values().map(|tris| self.only(tris)).collect();
        all.sort_by_key(|piece| std::cmp::Reverse(piece.tris.len()));
        all
    }

    pub fn only(&self, tris: Vec<[usize; 3]>) -> Self {
        let mut solid = Self::default();
        let mut known = BTreeMap::new();
        for tri in tris {
            solid.tris.push(tri.map(|i| {
                *known.entry(i).or_insert_with(|| {
                    solid.at.extend(self.at.get(i));
                    solid.skins.extend(self.skins.get(i));
                    solid.at.len() - 1
                })
            }));
        }
        solid
    }

    #[inline]
    pub fn corners(&self, &[a, b, c]: &[usize; 3]) -> [Vec3; 3] {
        let at = |i: usize| self.at.get(i).copied().unwrap_or(Vec3::NAN);
        [at(a), at(b), at(c)]
    }

    /// How far along the line from `from` it meets each triangle, behind it as well as ahead.
    pub fn crossings(&self, from: Vec3, along: Vec3) -> impl Iterator<Item = f32> + '_ {
        let tris = self.tris.iter().map(|tri| self.corners(tri));
        tris.filter_map(move |corners| struck(corners, from, along))
    }

    /// How far ahead of `from` it is first met, and which way the triangle met there faces.
    pub fn met(&self, from: Vec3, along: Vec3) -> Option<(f32, Vec3)> {
        let tris = self.tris.iter().map(|tri| self.corners(tri));
        let on = tris.filter_map(|corners| Some((struck(corners, from, along)?, corners)));
        let first = on
            .filter(|(on, _)| *on > 0.0)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        first.map(|(on, [a, b, c])| (on, (b - a).cross(c - a)))
    }

    /// Whether an edge of either goes through a triangle of the other.
    pub fn meets(&self, other: &Self) -> bool {
        let through = |a: &Self, b: &Self| {
            let edges = a.tris.iter().flat_map(|tri| {
                let [p, q, r] = a.corners(tri);
                [(p, q), (q, r), (r, p)]
            });
            let mut edges = edges.flat_map(|(from, to)| b.crossings(from, to - from));
            edges.any(|on| (0.0..=1.0).contains(&on))
        };
        let other = other.within(self.box_of());
        through(self, &other) || through(&other, self)
    }

    fn within(&self, (low, high): (Vec3, Vec3)) -> Self {
        let near = |tri: &&[usize; 3]| {
            let [a, b, c] = self.corners(tri);
            a.min(b).min(c).cmple(high).all() && a.max(b).max(c).cmpge(low).all()
        };
        self.only(self.tris.iter().filter(near).copied().collect())
    }

    /// The lowest and the highest corner of the box round it.
    pub fn box_of(&self) -> (Vec3, Vec3) {
        let start = (Vec3::MAX, Vec3::MIN);
        self.at
            .iter()
            .fold(start, |(low, high), p| (low.min(*p), high.max(*p)))
    }

    /// Which way each corner faces.
    pub fn normals(&self) -> Vec<Vec3> {
        let mut normals = vec![Vec3::ZERO; self.at.len()];
        for tri in &self.tris {
            let [a, b, c] = self.corners(tri);
            for i in tri {
                if let Some(normal) = normals.get_mut(*i) {
                    *normal += (b - a).cross(c - a);
                }
            }
        }
        let long = |normal: Vec3| normal.normalize_or(Vec3::Y);
        normals.into_iter().map(long).collect()
    }

    /// How many edges do not have exactly one triangle on each side.
    pub fn open_edges(&self) -> usize {
        let mut edges: BTreeMap<(usize, usize), i32> = BTreeMap::new();
        let mut uses: BTreeMap<(usize, usize), u8> = BTreeMap::new();
        for [a, b, c] in self.tris.iter().copied() {
            for (from, to) in [(a, b), (b, c), (c, a)] {
                let key = (from.min(to), from.max(to));
                *edges.entry(key).or_default() += if from < to { 1 } else { -1 };
                *uses.entry(key).or_default() += 1;
            }
        }
        let odd = |(turns, uses): &(&i32, &u8)| **turns != 0 || **uses % 2 != 0;
        edges.values().zip(uses.values()).filter(odd).count()
    }

    /// How many edges lie between two triangles that face opposite ways.
    pub fn torn_edges(&self) -> usize {
        let mut edges: BTreeMap<(usize, usize), (u8, i32)> = BTreeMap::new();
        for [a, b, c] in self.tris.iter().copied() {
            for (from, to) in [(a, b), (b, c), (c, a)] {
                let edge = edges.entry((from.min(to), from.max(to))).or_default();
                edge.0 += 1;
                edge.1 += if from < to { 1 } else { -1 };
            }
        }
        let torn = |((from, to), (uses, turns)): &(&(usize, usize), &(u8, i32))| {
            from != to && *uses == 2 && *turns != 0
        };
        edges.iter().filter(torn).count()
    }

    /// Each corner's motion under `palette`.
    pub fn motions(&self, palette: &[Mat4]) -> Vec<Mat4> {
        let own = |skin: &Skin| {
            let pulls = skin.joints.iter().zip(skin.weights);
            pulls.fold(Mat4::ZERO, |sum, (joint, weight)| {
                let bone = palette.get(usize::from(*joint)).copied();
                sum + bone.unwrap_or(Mat4::IDENTITY) * weight
            })
        };
        self.skins.iter().map(own).collect()
    }

    pub fn posed(&self, palette: &[Mat4]) -> Self {
        let moved = self.at.iter().zip(self.motions(palette));
        Self {
            at: moved.map(|(p, by)| by.transform_point3(*p)).collect(),
            ..self.clone()
        }
    }

    /// The share of triangles turned inside out in `now`, and the stretch that 1 edge in 200 exceeds.
    pub fn torn(&self, now: &Self, motions: &[Mat4]) -> (f32, f32) {
        let facing = |[a, b, c]: [Vec3; 3]| (b - a).cross(c - a);
        let (mut flips, mut longer) = (0_u16, Vec::new());
        for tri in &self.tris {
            let (rest, posed) = (self.corners(tri), now.corners(tri));
            let turned = tri.iter().fold(Vec3::ZERO, |sum, i| {
                let by = motions.get(*i).copied().unwrap_or(Mat4::IDENTITY);
                sum + by.transform_vector3(facing(rest))
            });
            flips += u16::from(facing(posed).dot(turned) < 0.0);
            for (i, j) in [(0, 1), (1, 2), (2, 0)] {
                let long = |of: [Vec3; 3]| {
                    of.get(i)
                        .zip(of.get(j))
                        .map_or(0.0, |(a, b)| a.distance(*b))
                };
                if long(rest) > 0.01 {
                    longer.push(long(posed) / long(rest));
                }
            }
        }
        longer.sort_by(f32::total_cmp);
        let most = longer.get(longer.len() - longer.len() / 200 - 1);
        let count = u16::try_from(self.tris.len()).unwrap_or(u16::MAX);
        (
            f32::from(flips) / f32::from(count),
            most.copied().unwrap_or(1.0),
        )
    }
}

/// How far along the line from `from` it meets a triangle.
pub fn struck([a, b, c]: [Vec3; 3], from: Vec3, along: Vec3) -> Option<f32> {
    let (ab, ac) = (b - a, c - a);
    let side = along.cross(ac);
    let det = ab.dot(side);
    let off = from - a;
    let right = off.dot(side) / det;
    if det.abs() <= 1e-9 || !(0.0..=1.0).contains(&right) {
        return None;
    }
    let ahead = off.cross(ab);
    let up = along.dot(ahead) / det;
    (up >= 0.0 && right + up <= 1.0).then(|| ac.dot(ahead) / det)
}

/// How far `p` is from a triangle.
pub fn away(p: Vec3, [a, b, c]: [Vec3; 3]) -> f32 {
    let normal = (b - a).cross(c - a);
    let inside = [(a, b), (b, c), (c, a)]
        .iter()
        .all(|(from, to)| (*to - *from).cross(p - *from).dot(normal) >= 0.0);
    if inside && normal != Vec3::ZERO {
        return (p - a).dot(normal.normalize()).abs();
    }
    let side = |from: Vec3, to: Vec3| {
        let along = to - from;
        let share = (p - from).dot(along) / along.length_squared().max(1e-12);
        p.distance(from + along * share.clamp(0.0, 1.0))
    };
    side(a, b).min(side(b, c)).min(side(c, a))
}

fn top(root: &[usize], mut i: usize) -> usize {
    while let Some(&up) = root.get(i).filter(|up| **up != i) {
        i = up;
    }
    i
}
