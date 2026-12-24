use loom_render::{Skin, Vec3};

use super::drape::{Drape, ROWS, TORN};
use crate::count::{float, mix, noise, step, whole};
use crate::doll::Doll;
use crate::form::weigh::{Weigher, skin};
use crate::needle::goods::Goods;
use crate::needle::kit::{Bead, Kit, Painted};
use crate::pattern::Bone;

impl Drape {
    fn folded(&self, u: f32, t: f32) -> Vec3 {
        let bearing = self.bearing(u);
        let folds = if self.collar() { 11.0 } else { 9.0 };
        let deep = self.deep() * step(0.05, 0.9, t);
        let wave = (bearing * folds).sin() + 0.35 * (bearing * (folds * 2.0 + 1.0) + 1.3).sin();
        let tongue = noise(Vec3::new(u * 17.0, 3.7, 1.3)) * 0.65
            + noise(Vec3::new(u * 43.0, 9.1, 4.2)) * 0.35;
        let short = 1.0 - self.garment.ragged * (0.42 * tongue).min(TORN);
        let dir = Vec3::new(bearing.sin(), 0.0, bearing.cos());
        self.place(u, t * short) + dir * (wave.max(-0.6) * deep)
    }

    fn pulls(&self, weigher: &Weigher, at: Vec3, u: f32, t: f32) -> Skin {
        let parts = if self.closed() {
            self.columns
        } else {
            self.columns - 1
        };
        let round = u * float(parts);
        let low = whole(round, parts);
        let aside = round - float(low);
        let next = if self.closed() {
            (low + 1) % self.columns
        } else {
            (low + 1).min(self.columns - 1)
        };
        let low = if self.closed() {
            low % self.columns
        } else {
            low
        };
        let down = t * float(ROWS);
        let row = whole(down, ROWS - 1);
        let part = down - float(row);
        let mut pulls = Vec::with_capacity(8);
        for (column, share) in [(low, 1.0 - aside), (next, aside)] {
            if row > 0 {
                pulls.push((self.slot(column, row), share * (1.0 - part)));
            }
            pulls.push((self.slot(column, row + 1), share * part));
        }
        if row == 0 {
            let own = weigher.skin_on(at, self.garment.cut.on);
            let held = own.joints.into_iter().zip(own.weights);
            pulls.extend(held.map(|(joint, share)| (usize::from(joint), share * (1.0 - part))));
        }
        skin(pulls)
    }

    pub(crate) fn weave(&self, doll: &Doll, over: &[Self], near: bool) -> Goods {
        let weigher = Weigher::new(&doll.field, &doll.pattern);
        let (wide, tall) = if near { (48, 6) } else { (20, 3) };
        let unit = doll.field.unit;
        let point = |i: usize, j: usize| -> Painted {
            let hem = if near { 0.0 } else { 0.21 };
            let even = float(j) / float(tall);
            let t = even + hem * even * even * (1.0 - even) * 4.0 / 3.0;
            let u = float(i) / float(wide);
            let at = self.folded(u, t);
            let h = 0.004;
            let along = self.folded(u + h, t) - self.folded(u - h, t);
            let down = self.folded(u, (t + h).min(1.0)) - self.folded(u, (t - h).max(0.0));
            let normal = down.cross(along).normalize_or(Vec3::Y);
            let shade = mix(1.0, 0.86, step(0.25, 0.0, t));
            let colour = [shade; 3];
            (at, normal, colour, self.pulls(&weigher, at, u, t))
        };
        let shown = |i: &usize| {
            let at = self.place(float(*i) / float(wide), 0.5);
            !over.iter().any(|other| other.hides(at, self))
        };
        let columns: Vec<usize> = (0..=wide).collect();
        let mut goods = Goods::default();
        for run in columns.split(|i| !shown(i)).filter(|run| run.len() > 1) {
            let row = |j: usize| run.iter().map(|&i| point(i, j)).collect();
            let tuck = |&i: &usize| -> Painted {
                let at = self.tucked(doll, float(i) / float(wide));
                let (_, normal, _, _) = point(i, 0);
                let skin = weigher.skin_on(at, &[Bone::Hips]);
                (at, normal, [0.62; 3], skin)
            };
            let top = (near && !self.collar()).then(|| run.iter().map(tuck).collect());
            let grid: Vec<Vec<Painted>> = top.into_iter().chain((0..=tall).map(row)).collect();
            self.panel(&mut goods, &grid, unit);
            if near {
                self.edges(&mut goods, &grid, run.len() > wide, unit);
            }
        }
        goods
    }

    fn panel(&self, goods: &mut Goods, grid: &[Vec<Painted>], unit: f32) {
        let tall = grid.len() - 1;
        let trim = self.garment.trim;
        let split = if trim.is_some() { tall - 1 } else { tall };
        let bands = [
            (self.garment.stuff, 0, split),
            (trim.unwrap_or_default(), split, tall),
        ];
        for (stuff, from, to) in bands.into_iter().filter(|(_, from, to)| from < to) {
            let rows = grid.get(from..=to).unwrap_or_default();
            for inner in [false, true] {
                let mut kit = Kit {
                    goods: &mut *goods,
                    stuff,
                    nap: if inner { 0.0 } else { 1.0 },
                };
                let side = |&(at, normal, [shade, ..], skin): &Painted| {
                    let (at, normal, dark) = if inner {
                        (at - normal * (0.010 * unit), -normal, 0.62)
                    } else {
                        (at, normal, 1.0)
                    };
                    (at, normal, stuff.colour.map(|c| c * shade * dark), skin)
                };
                let own: Vec<Vec<Painted>> = rows
                    .iter()
                    .map(|row| row.iter().map(side).collect())
                    .collect();
                kit.painted(&own);
            }
        }
    }

    fn edges(&self, goods: &mut Goods, grid: &[Vec<Painted>], whole: bool, unit: f32) {
        let closed = self.closed() && whole;
        let bead = |&(at, normal, _, skin): &Painted| Bead {
            at: at - normal * (0.005 * unit),
            up: normal,
            round: 0.0085 * unit,
            skin,
        };
        let mut kit = Kit {
            goods,
            stuff: self.garment.trim.unwrap_or(self.garment.stuff),
            nap: 0.6,
        };
        if let Some(low) = grid.last() {
            let count = low.len() - usize::from(closed);
            let beads: Vec<Bead> = low.iter().take(count).map(bead).collect();
            kit.tube(&beads, 4, closed);
        }
        if !closed {
            for side in [<[Painted]>::first, <[Painted]>::last] {
                let beads: Vec<Bead> = grid.iter().filter_map(|row| side(row)).map(bead).collect();
                kit.tube(&beads, 4, false);
            }
        }
    }
}
