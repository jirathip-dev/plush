use std::collections::BTreeMap;

use loom_procgen::MeshData;
use loom_render::Vec3;

use crate::count::{index, slot};
use crate::stuff::Stuff;

const SLIVER: f32 = 0.14;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Tri {
    pub(crate) corners: [u32; 3],
    pub(crate) stuff: Stuff,
    pub(crate) rank: usize,
    pub(crate) chart: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Sheet {
    pub(crate) at: Vec<Vec3>,
    pub(crate) normal: Vec<Vec3>,
    pub(crate) shade: Vec<f32>,
    pub(crate) tris: Vec<Tri>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Line {
    pub(crate) points: Vec<u32>,
    pub(crate) closed: bool,
}

impl Sheet {
    pub(crate) fn new(mesh: MeshData, stuff: Stuff) -> Self {
        let (corners, _) = mesh.index.as_chunks::<3>();
        let tri = |&corners: &[u32; 3]| Tri {
            corners,
            stuff,
            rank: 0,
            chart: 0,
        };
        let shade = mesh.colour.iter().map(|[r, ..]| f32::from(*r) / 255.0);
        Self {
            tris: corners.iter().map(tri).collect(),
            shade: shade.collect(),
            at: mesh.at,
            normal: mesh.normal,
        }
    }

    pub(crate) fn place(&self, corner: u32) -> Vec3 {
        self.at.get(slot(corner)).copied().unwrap_or(Vec3::ZERO)
    }

    pub(crate) fn facing(&self, corner: u32) -> Vec3 {
        let normal = self.normal.get(slot(corner));
        normal.copied().unwrap_or(Vec3::Y)
    }

    pub(crate) fn centre(&self, tri: &Tri) -> Vec3 {
        let [a, b, c] = tri.corners.map(|corner| self.place(corner));
        (a + b + c) / 3.0
    }

    pub(crate) fn cut(
        &mut self,
        field: impl Fn(Vec3) -> f32,
        keep: bool,
        mut within: impl FnMut(&mut Tri),
    ) -> Vec<Line> {
        let mut knife = Knife::over(self, &field);
        knife.settle(self, &field);
        let tris = std::mem::take(&mut self.tris);
        for tri in tris {
            let sides = tri.corners.map(|corner| knife.value(corner));
            if sides.iter().all(|&d| d >= 0.0) && sides.iter().any(|&d| d > 0.0) {
                if keep {
                    self.tris.push(tri);
                }
                continue;
            }
            let [inner, outer] = knife.halves(self, &tri, &field);
            knife.trace(&inner);
            for corners in fan(&inner) {
                let mut own = Tri { corners, ..tri };
                within(&mut own);
                self.tris.push(own);
            }
            if keep {
                let rest = fan(&outer).map(|corners| Tri { corners, ..tri });
                self.tris.extend(rest);
            }
        }
        knife.lines()
    }
}

fn fan(shape: &[u32]) -> impl Iterator<Item = [u32; 3]> + '_ {
    let first = shape.first().copied().unwrap_or(0);
    let pairs = shape.iter().skip(1).zip(shape.iter().skip(2));
    pairs.map(move |(&b, &c)| [first, b, c])
}

struct Knife {
    values: Vec<f32>,
    cuts: BTreeMap<[u32; 2], u32>,
    line: Vec<[u32; 2]>,
}

impl Knife {
    fn over(sheet: &Sheet, field: &impl Fn(Vec3) -> f32) -> Self {
        Self {
            values: sheet.at.iter().map(|&p| field(p)).collect(),
            cuts: BTreeMap::new(),
            line: Vec::new(),
        }
    }

    fn value(&self, corner: u32) -> f32 {
        self.values.get(slot(corner)).copied().unwrap_or(1.0)
    }

    fn settle(&mut self, sheet: &mut Sheet, field: &impl Fn(Vec3) -> f32) {
        let mut moves: BTreeMap<u32, (f32, Vec3)> = BTreeMap::new();
        for tri in &sheet.tris {
            let [a, b, c] = tri.corners;
            for [from, to] in [[a, b], [b, c], [c, a], [b, a], [c, b], [a, c]] {
                let (here, there) = (self.value(from), self.value(to));
                if here * there >= 0.0 {
                    continue;
                }
                let share = here / (here - there);
                let known = moves.get(&from).is_none_or(|(old, _)| share < *old);
                if share < SLIVER && known {
                    let at = sheet.place(from).lerp(sheet.place(to), share);
                    moves.insert(from, (share, at));
                }
            }
        }
        for (corner, (_, at)) in moves {
            if field(at).is_finite()
                && let (Some(place), Some(value)) = (
                    sheet.at.get_mut(slot(corner)),
                    self.values.get_mut(slot(corner)),
                )
            {
                *place = at;
                *value = 0.0;
            }
        }
    }

    fn crossing(
        &mut self,
        sheet: &mut Sheet,
        [a, b]: [u32; 2],
        field: &impl Fn(Vec3) -> f32,
    ) -> u32 {
        let key = [a.min(b), a.max(b)];
        if let Some(&known) = self.cuts.get(&key) {
            return known;
        }
        let [a, b] = key;
        let (mut low, mut high) = (0.0_f32, 1.0_f32);
        let (from, to) = (sheet.place(a), sheet.place(b));
        let (start, mut ends) = (self.value(a), [self.value(a), self.value(b)]);
        let mut share = ends[0] / (ends[0] - ends[1]);
        for _ in 0..3 {
            let d = field(from.lerp(to, share));
            if (d < 0.0) == (start < 0.0) {
                (low, ends[0]) = (share, d);
            } else {
                (high, ends[1]) = (share, d);
            }
            let part = ends[0] / (ends[0] - ends[1]);
            share = low + (high - low) * if part.is_finite() { part } else { 0.5 };
        }
        let share = share.clamp(0.05, 0.95);
        let normal = sheet.facing(a).lerp(sheet.facing(b), share);
        let light = |corner: u32| sheet.shade.get(slot(corner)).copied().unwrap_or(1.0);
        let dark = light(a) + (light(b) - light(a)) * share;
        let new = index(sheet.at.len());
        sheet.at.push(from.lerp(to, share));
        sheet.normal.push(normal.normalize_or(Vec3::Y));
        sheet.shade.push(dark);
        self.values.push(0.0);
        self.cuts.insert(key, new);
        new
    }

    fn halves(
        &mut self,
        sheet: &mut Sheet,
        tri: &Tri,
        field: &impl Fn(Vec3) -> f32,
    ) -> [Vec<u32>; 2] {
        let mut halves = [Vec::with_capacity(4), Vec::with_capacity(4)];
        let [a, b, c] = tri.corners;
        for [from, to] in [[a, b], [b, c], [c, a]] {
            let (here, there) = (self.value(from), self.value(to));
            let [inner, outer] = &mut halves;
            if here <= 0.0 {
                inner.push(from);
            }
            if here >= 0.0 {
                outer.push(from);
            }
            if here * there < 0.0 {
                let new = self.crossing(sheet, [from, to], field);
                inner.push(new);
                outer.push(new);
            }
        }
        if halves[0].len() < 3 {
            halves[0].clear();
        }
        if halves[1].len() < 3 || halves[0].len() + halves[1].len() == 6 && halves[0] == halves[1] {
            halves[1].clear();
        }
        halves
    }

    fn trace(&mut self, inner: &[u32]) {
        let on: Vec<bool> = inner.iter().map(|&c| self.value(c) == 0.0).collect();
        if on.iter().all(|on| *on) {
            return;
        }
        let next = inner.iter().zip(&on).cycle().skip(1);
        for ((&a, on_a), (&b, on_b)) in inner.iter().zip(&on).zip(next) {
            if *on_a && *on_b {
                self.line.push([a, b]);
            }
        }
    }

    fn lines(self) -> Vec<Line> {
        let mut next: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        let mut heads: BTreeMap<u32, usize> = BTreeMap::new();
        for [a, b] in self.line {
            next.entry(a).or_default().push(b);
            *heads.entry(b).or_default() += 1;
        }
        let mut lines = Vec::new();
        loop {
            let open = next.iter().find(|(a, _)| !heads.contains_key(a));
            let Some(start) = open.or(next.iter().next()).map(|(a, _)| *a) else {
                return lines;
            };
            let mut points = vec![start];
            let mut last = start;
            while let Some(onward) = next.get_mut(&last) {
                let step = onward.pop();
                if onward.is_empty() {
                    next.remove(&last);
                }
                let Some(step) = step else { break };
                if let Some(count) = heads.get_mut(&step) {
                    *count -= 1;
                    if *count == 0 {
                        heads.remove(&step);
                    }
                }
                last = step;
                if step == start {
                    break;
                }
                points.push(step);
            }
            let closed = last == start;
            if points.len() > 2 {
                lines.push(Line { points, closed });
            }
        }
    }
}
