use loom_render::{Mat4, Skin, Vec2, Vec3};

use super::{Cover, Doll};
use crate::count::{float, mirrored, mix};
use crate::form::weigh::{self, Weigher};
use crate::needle::goods::Goods;
use crate::needle::kit::{Kit, Spot};
use crate::pattern::{Bone, Form, Piece};

type Outline = Vec<[f32; 2]>;

const STEM: usize = 24;
const STEPS: f32 = 256.0;
const BROAD: f32 = 0.075;
const ALONG: f32 = 1e-2;

#[derive(Clone, Copy, Debug)]
enum Detail {
    Fine,
    Plain,
    Least,
}

fn stuffed(long: f32, [from, end]: [f32; 2], [cap, side]: [usize; 2]) -> Outline {
    let tip = (0..cap).map(|i| {
        let turn = float(i) / float(cap) * std::f32::consts::FRAC_PI_2;
        [end * turn.sin(), long + end * turn.cos()]
    });
    let flank = (0..=side).map(|i| {
        let t = 1.0 - float(i) / float(side);
        [mix(from, end, t.powf(1.7)), long * t]
    });
    tip.chain(flank)
        .chain([[from * 0.8, -from * 0.6]])
        .collect()
}

fn capped(long: f32, [from, end]: [f32; 2], rings: &[f32]) -> Outline {
    let cap = rings.iter().map(|&t| {
        let high = (1.0 - t * t).max(0.0).sqrt();
        [end * t, long + end * high]
    });
    cap.chain([[from, 0.0], [from * 0.8, -from * 0.6]])
        .collect()
}

fn round(size: Vec3, count: usize) -> Outline {
    let ring = |i: usize| {
        let turn = float(i) / float(count) * std::f32::consts::PI;
        [size.x * 0.5 * turn.sin(), size.y * 0.5 * turn.cos()]
    };
    (0..=count).map(ring).collect()
}

fn pinned(long: f32, [stem, knob]: [f32; 2], rings: usize) -> Outline {
    let neck = (stem / knob.max(1e-4)).clamp(0.0, 1.0).asin();
    let ball = (0..=rings).map(|i| {
        let turn = float(i) / float(rings) * (std::f32::consts::PI - neck);
        [knob * turn.sin(), long + knob * turn.cos()]
    });
    ball.chain([[stem, 0.0], [stem * 0.8, -stem * 0.6]])
        .collect()
}

fn upright(form: Form) -> (Vec3, f32) {
    match form {
        Form::Bar { to, end, .. } | Form::Pin { to, end, .. } => {
            (to.normalize_or(Vec3::Y), to.length() + end)
        }
        Form::Ball(size) | Form::Block { size, .. } => (Vec3::Y, size.y * 0.5),
    }
}

fn outline(form: Form, broad: f32, detail: Detail) -> (Outline, usize) {
    match (form, detail) {
        (Form::Bar { to, from, end }, _) => {
            let (long, ends) = (to.length(), [from, end]);
            match detail {
                Detail::Fine if from > broad => (stuffed(long, ends, [4, 6]), 16),
                Detail::Plain if from > broad => (stuffed(long, ends, [2, 2]), 4),
                Detail::Fine => (capped(long, ends, &[0.0, 0.7, 1.0]), 6),
                Detail::Plain => (capped(long, ends, &[0.0, 1.0]), 4),
                Detail::Least => (vec![[0.0, long + end], [from, -from * 0.6]], 3),
            }
        }
        (Form::Pin { to, from, end }, _) => {
            let (rings, sides) = match detail {
                Detail::Fine => (8, 14),
                Detail::Plain => (4, 5),
                Detail::Least => (2, 3),
            };
            (pinned(to.length(), [from, end], rings), sides)
        }
        (Form::Ball(size) | Form::Block { size, .. }, Detail::Fine) => (round(size, 6), 16),
        (Form::Ball(size) | Form::Block { size, .. }, Detail::Plain) => (round(size, 3), 4),
        (Form::Ball(size) | Form::Block { size, .. }, Detail::Least) => (round(size, 2), 3),
    }
}

fn laid(piece: &Piece, world: &Mat4, own: impl Fn(Vec3) -> Vec3) -> Spot {
    let (long, _) = upright(piece.form);
    let up = own(turned(world, long));
    let mut spot = Spot::on(own(world.w_axis.truncate()), up, Skin::default());
    let level = if long.cross(Vec3::Z).length() < ALONG {
        Vec3::X.cross(long).normalize_or(Vec3::Z)
    } else {
        Vec3::Z
    };
    spot.ahead = own(turned(world, level));
    spot.aside = spot.up.cross(spot.ahead).normalize_or(Vec3::X);
    spot.wide = [1.0, piece.flat.clamp(0.05, 1.0)];
    spot
}

#[derive(Clone, Debug)]
pub(crate) struct Lathed {
    spot: Spot,
    rows: Outline,
}

impl Lathed {
    pub(crate) fn new(piece: &Piece, world: &Mat4, unit: f32) -> Self {
        let (rows, _) = outline(piece.form, BROAD * unit, Detail::Fine);
        let spot = laid(piece, world, |v| v);
        Self { spot, rows }
    }

    pub(crate) fn along(&self, dir: Vec3) -> f32 {
        let spot = &self.spot;
        let [wide, deep] = spot.wide;
        let across = Vec2::new(spot.aside.dot(dir) * wide, spot.ahead.dot(dir) * deep).length();
        let (at, up) = (spot.at.dot(dir), spot.up.dot(dir));
        let rows = self.rows.iter();
        rows.map(|[round, high]| at + up * high + across * round)
            .fold(f32::MIN, f32::max)
    }
}

impl Doll {
    pub(crate) fn tufts(&self, goods: &mut Goods, cover: &Cover, near: bool) {
        let shown = self.shown(cover);
        let broad = BROAD * self.field.unit;
        let all = |detail: Detail| {
            let own = shown.iter().map(move |(piece, spot)| {
                let (rows, sides) = outline(piece.form, broad, detail);
                (*piece, spot, rows, sides)
            });
            own.collect::<Vec<_>>()
        };
        let finest = if near { Detail::Fine } else { Detail::Plain };
        let fits = |tufts: &Vec<(&Piece, &Spot, Outline, usize)>| {
            let tris = tufts
                .iter()
                .map(|(_, _, rows, sides)| (rows.len() - 1) * sides * 2);
            tris.sum::<usize>() <= cover.tufts
        };
        let tufts = [finest, Detail::Plain].map(all).into_iter().find(fits);
        for (piece, spot, rows, sides) in tufts.unwrap_or_else(|| all(Detail::Least)) {
            let stuff = piece.stuff.unwrap_or(self.pattern.stuff);
            goods.stiff(|goods| {
                let nap = 0.7;
                Kit { goods, stuff, nap }.lathe(spot, &rows, sides);
            });
        }
    }

    pub(crate) fn sinks(&self, piece: &Piece, right: bool) -> bool {
        let world = self.rest.bone(piece.bone, true) * crate::form::solid::placed(piece);
        let (up, high) = upright(piece.form);
        let top = world.w_axis.truncate() + turned(&world, up) * high;
        self.field.distance(if right { top } else { mirrored(top) }) < 0.0
    }

    fn shown(&self, cover: &Cover) -> Vec<(&Piece, Spot)> {
        let whole = |piece: &&Piece| piece.loose && !piece.hollow && piece.sound();
        let weigher = Weigher::new(&self.field, &self.pattern);
        let mut shown = Vec::new();
        for piece in self.pattern.pieces.iter().filter(whole) {
            let world = self.rest.bone(piece.bone, true) * crate::form::solid::placed(piece);
            let sides: &[bool] = if piece.pair { &[true, false] } else { &[true] };
            for &right in sides {
                let own = |v: Vec3| if right { v } else { mirrored(v) };
                let spot = laid(piece, &world, own);
                let (at, up) = (spot.at, spot.up);
                let skin = (0..6).fold(at, |p, _| p + up * (-self.field.distance(p)).max(0.0));
                let covered = (cover.hidden)(skin) || (cover.flat)(skin);
                if self.sinks(piece, right)
                    || covered
                    || pierces(cover, piece.form, |v| own(world.transform_point3(v)))
                {
                    continue;
                }
                let bend = if piece.bone == Bone::Hips {
                    weigher.skin(skin)
                } else {
                    weigh::rigid(piece.bone, right)
                };
                shown.push((piece, Spot { skin: bend, ..spot }));
            }
        }
        shown
    }
}

fn pierces(cover: &Cover, form: Form, place: impl Fn(Vec3) -> Vec3) -> bool {
    let Form::Pin { to, from, end } = form else {
        return false;
    };
    let mut stem = (0..=STEM).map(|i| to * (float(i) / float(STEM)));
    let in_hat = (cover.sits)(place(to)) > -end || stem.any(|p| (cover.sits)(place(p)) > -from);
    in_hat || (cover.off_cloth)(place(to)) < end || !clears(cover, to, from, place)
}

fn clears(cover: &Cover, to: Vec3, round: f32, place: impl Fn(Vec3) -> Vec3) -> bool {
    let long = to.length();
    let next = |along: &f32| {
        let off = (cover.off_cloth)(place(to * (along / long))) - round;
        (off > 0.0).then(|| along + off.max(long / STEPS))
    };
    std::iter::successors(Some(0.0), next).any(|along| along >= long)
}

fn turned(world: &Mat4, v: Vec3) -> Vec3 {
    world.transform_vector3(v).normalize_or(Vec3::Y)
}

#[cfg(test)]
mod tests;
