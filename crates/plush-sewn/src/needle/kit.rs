use loom_render::{Skin, Vec3};

use crate::count::{float, slot};
use crate::needle::goods::{Corner, Goods};
use crate::stuff::Stuff;

pub(crate) struct Kit<'a> {
    pub(crate) goods: &'a mut Goods,
    pub(crate) stuff: Stuff,
    pub(crate) nap: f32,
}

pub(crate) type Painted = (Vec3, Vec3, [f32; 3], Skin);

#[derive(Clone, Copy, Debug)]
pub(crate) struct Bead {
    pub(crate) at: Vec3,
    pub(crate) up: Vec3,
    pub(crate) round: f32,
    pub(crate) skin: Skin,
}

impl<'a> Kit<'a> {
    pub(crate) const fn of(goods: &'a mut Goods, stuff: Stuff, nap: f32) -> Self {
        Self { goods, stuff, nap }
    }
}

impl Kit<'_> {
    fn corner(&mut self, at: Vec3, normal: Vec3, uv: [f32; 2], shade: f32, skin: Skin) -> u32 {
        let corner = Corner {
            at,
            normal,
            uv,
            colour: self.stuff.colour.map(|c| c * shade),
            fur: self.nap,
        };
        self.goods.of(self.stuff.fabric).push(corner, skin)
    }

    fn face(&mut self, [a, b, c]: [u32; 3]) {
        let mesh = self.goods.of(self.stuff.fabric);
        let own = |corner: u32| {
            let vertex = mesh.vertices.get(slot(corner));
            vertex.map_or((Vec3::ZERO, Vec3::ZERO), |v| (v.at.into(), v.normal.into()))
        };
        let [(pa, na), (pb, nb), (pc, nc)] = [a, b, c].map(own);
        let out = (pb - pa).cross(pc - pa).dot(na + nb + nc);
        mesh.indices
            .extend(if out < 0.0 { [a, c, b] } else { [a, b, c] });
    }

    pub(crate) fn tube(&mut self, beads: &[Bead], sides: usize, ring: bool) {
        let count = beads.len();
        if count < 2 || sides < 3 {
            return;
        }
        let near = |i: usize, by: usize| {
            let far = if ring {
                (i + by) % count
            } else {
                (i + by).min(count + 1)
            };
            beads.get(far).map(|bead| bead.at)
        };
        let mut rows = Vec::with_capacity(count);
        for (i, bead) in beads.iter().enumerate() {
            let before = if i > 0 {
                near(i - 1, 0)
            } else {
                near(count - 1, 0).filter(|_| ring)
            };
            let ahead = near(i, 1).unwrap_or(bead.at) - before.unwrap_or(bead.at);
            let ahead = ahead.normalize_or(Vec3::X);
            let aside = ahead.cross(bead.up).normalize_or(Vec3::Y);
            let up = aside.cross(ahead);
            let row: Vec<u32> = (0..sides)
                .map(|side| {
                    let turn = float(side) / float(sides) * std::f32::consts::TAU;
                    let out = up * turn.cos() + aside * turn.sin();
                    let shade = 0.86 + 0.14 * turn.cos();
                    let uv = [float(i) * 0.25, float(side) / float(sides)];
                    self.corner(bead.at + out * bead.round, out, uv, shade, bead.skin)
                })
                .collect();
            rows.push(row);
        }
        for (i, row) in rows.iter().enumerate() {
            let next = if i + 1 < count {
                rows.get(i + 1)
            } else {
                rows.first().filter(|_| ring)
            };
            if let Some(next) = next {
                self.band(row, next, true);
            }
        }
        if !ring {
            for (row, flip) in [(rows.first(), false), (rows.last(), true)] {
                self.lid(row.map_or(&[], Vec::as_slice), flip);
            }
        }
    }

    fn lid(&mut self, row: &[u32], flip: bool) {
        let first = row.first().copied().unwrap_or(0);
        let mesh = self.goods.of(self.stuff.fabric);
        for (&b, &c) in row.iter().skip(1).zip(row.iter().skip(2)) {
            let turned = if flip { [first, b, c] } else { [first, c, b] };
            mesh.indices.extend(turned);
        }
    }

    pub(crate) fn band(&mut self, low: &[u32], high: &[u32], round: bool) {
        let count = low.len().min(high.len());
        let last = if round {
            count
        } else {
            count.saturating_sub(1)
        };
        let at = |row: &[u32], i: usize| row.get(i % count.max(1)).copied().unwrap_or(0);
        for i in 0..last {
            let [a, b] = [at(low, i), at(low, i + 1)];
            let [c, d] = [at(high, i), at(high, i + 1)];
            self.face([a, b, c]);
            self.face([b, d, c]);
        }
    }

    pub(crate) fn cloth(&mut self, rows: &[Vec<(Vec3, Vec3)>], skin: Skin) {
        let colour = self.stuff.colour;
        let row = |row: &Vec<(Vec3, Vec3)>| -> Vec<Painted> {
            row.iter()
                .map(|&(at, normal)| (at, normal, colour, skin))
                .collect()
        };
        let rows: Vec<_> = rows.iter().map(row).collect();
        self.painted(&rows);
    }

    pub(crate) fn painted(&mut self, rows: &[Vec<Painted>]) {
        let mut last: Option<Vec<u32>> = None;
        for (j, row) in rows.iter().enumerate() {
            let own: Vec<u32> = row
                .iter()
                .enumerate()
                .map(|(i, &(at, normal, colour, skin))| {
                    self.stuff.colour = colour;
                    self.corner(at, normal, [float(i) * 0.25, float(j) * 0.25], 1.0, skin)
                })
                .collect();
            if let Some(last) = &last {
                self.band(last, &own, false);
            }
            last = Some(own);
        }
    }

    pub(crate) fn lathe(&mut self, spot: &Spot, profile: &[[f32; 2]], sides: usize) {
        let mut last: Option<Vec<u32>> = None;
        let own = |i: usize| profile.get(i).copied();
        for (i, &[round, high]) in profile.iter().enumerate() {
            let before = own(i.saturating_sub(1)).unwrap_or([round, high]);
            let after = own(i + 1).unwrap_or([round, high]);
            let run = [after[0] - before[0], after[1] - before[1]];
            let row: Vec<u32> = (0..sides)
                .map(|side| {
                    let turn = float(side) / float(sides) * std::f32::consts::TAU;
                    let (s, c) = turn.sin_cos();
                    let [wide, deep] = spot.wide;
                    let out = spot.aside * (s * wide) + spot.ahead * (c * deep);
                    let lean = spot.aside * (s / wide) + spot.ahead * (c / deep);
                    let normal = lean * -run[1] + spot.up * run[0];
                    let at = spot.at + out * round + spot.up * high;
                    let uv = [float(side) / float(sides) * 4.0, high * 6.0];
                    self.corner(at, normal, uv, 1.0, spot.skin)
                })
                .collect();
            if let Some(last) = &last {
                self.band(&row, last, true);
            }
            last = Some(row);
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Spot {
    pub(crate) at: Vec3,
    pub(crate) aside: Vec3,
    pub(crate) up: Vec3,
    pub(crate) ahead: Vec3,
    pub(crate) wide: [f32; 2],
    pub(crate) skin: Skin,
}

impl Spot {
    pub(crate) fn on(at: Vec3, up: Vec3, skin: Skin) -> Self {
        let up = up.normalize_or(Vec3::Y);
        let level = if up.y.abs() > 0.95 {
            Vec3::NEG_Z * up.y.signum()
        } else {
            Vec3::Y
        };
        let ahead = (level - up * level.dot(up)).normalize_or(Vec3::Z);
        Self {
            at,
            aside: up.cross(ahead),
            up,
            ahead,
            wide: [1.0, 1.0],
            skin,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stuff::Fabric;

    fn facings(from: Vec3, along: Vec3, sides: usize) -> (usize, Vec<f32>) {
        let up = along.any_orthonormal_vector();
        let bead = |i: usize| Bead {
            at: from + along * float(i),
            up,
            round: 0.013,
            skin: Skin::default(),
        };
        let mut goods = Goods::default();
        let mut kit = Kit::of(&mut goods, Fabric::FELT.dyed([0.5; 3]), 0.0);
        kit.tube(&[0, 1, 2].map(bead), sides, false);
        let middle = from + along;
        let mesh = kit.goods.of(Fabric::FELT);
        let place = |i: &u32| mesh.vertices.get(slot(*i)).map(|v| Vec3::from(v.at));
        let caps = mesh.indices.chunks(3).filter_map(|tri| {
            let corners: Vec<Vec3> = tri.iter().filter_map(place).collect();
            let [a, b, c] = corners.try_into().ok()?;
            let facing = (b - a).cross(c - a).normalize_or_zero();
            let out = (a - middle).dot(along).signum();
            let capped = facing.dot(along).abs() > 0.9;
            capped.then(|| facing.dot(along) * out)
        });
        (mesh.triangles(), caps.collect())
    }

    #[test]
    fn both_caps_of_an_open_tube_face_away_from_it() {
        for i in 0..40_usize {
            let turn = float(i) * 2.4;
            let along = Vec3::new(turn.sin(), float(i) * 0.05 - 1.0, turn.cos()).normalize();
            for sides in [3, 4, 6, 28] {
                let from = Vec3::new(0.31, 1.27, -0.18) * float(i % 7);
                let (tris, caps) = facings(from, along, sides);
                assert_eq!(tris, 4 * sides + 2 * (sides - 2));
                assert_eq!(caps.len(), 2 * (sides - 2), "{along} {sides}");
                assert!(caps.iter().all(|out| *out > 0.0), "{along} {sides}");
            }
        }
    }
}
