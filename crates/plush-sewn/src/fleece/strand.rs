use std::f32::consts::TAU;

use loom_render::Vec3;

use super::POINTS;
use super::tuft::{Tuft, hash, nearest};
use crate::count::float;
use crate::stuff::Wool;

pub(super) type Points = [[f32; 4]; POINTS];

#[derive(Clone, Copy, Debug)]
pub(super) struct Place {
    pub(super) at: Vec3,
    pub(super) normal: Vec3,
    pub(super) colour: Vec3,
    pub(super) length: f32,
}

pub(super) struct Chances([Vec3; 3]);

const WHOLE: f32 = 255.0;

struct Curl {
    long: f32,
    turn: f32,
    rise: f32,
    frizz: f32,
    sway: f32,
    fine: f32,
    shade: f32,
}

impl Chances {
    pub(super) fn of(seed: u32, index: u32) -> Self {
        let [_, _, high, low] = index.to_be_bytes().map(u32::from);
        let at = |salt| hash([index, high * 256 + low, seed], salt);
        Self([at(31), at(77), at(113)])
    }
}

fn hand(chance: f32) -> f32 {
    if chance > 0.5 { 1.0 } else { -1.0 }
}

fn along(slot: usize) -> f32 {
    float(slot) / float(POINTS - 1)
}

fn risen(share: f32) -> f32 {
    1.0 - (1.0 - share).powi(2)
}

impl Wool {
    pub(super) fn strand(&self, place: &Place, chances: &Chances) -> (Points, [f32; 3]) {
        let Chances([kind, own, more]) = chances;
        let tuft = nearest(place.at / self.tuft, place.normal);
        let mark = hash(tuft.cell, 911);
        let [strays, stray] = self.stray;
        let [felted, short] = self.under;
        let loose = strays + self.fuzz;
        let curl = if kind.x < strays {
            Curl {
                long: stray * (0.6 + 0.8 * own.x),
                turn: hand(own.y) * (0.6 + 2.4 * own.z),
                rise: 0.40 + 0.45 * more.x,
                frizz: 0.03,
                sway: hand(mark.x) * (0.9 + 0.7 * mark.y),
                fine: 0.72,
                shade: 0.90 + 0.14 * mark.x + 0.12 * own.y,
            }
        } else if kind.x < loose {
            Curl {
                long: self.length * (0.30 + 0.35 * own.x),
                turn: hand(own.y) * (0.8 + 2.2 * own.z),
                rise: self.stand * (0.35 + 0.5 * more.x),
                frizz: 0.05,
                sway: 0.6 * (more.y - 0.5),
                fine: 0.55,
                shade: 0.94 + 0.12 * own.y,
            }
        } else if kind.x < loose + felted {
            Curl {
                long: short * (0.6 + 0.8 * own.x),
                turn: hand(own.y) * (1.0 + 2.5 * own.z),
                rise: self.stand.min(1.0) * (0.25 + 0.5 * more.x),
                frizz: 0.03,
                sway: 0.0,
                fine: 1.0,
                shade: 0.90 + 0.12 * own.y,
            }
        } else {
            let shade = 0.88 + 0.16 * hash(tuft.cell, 914).x + 0.12 * own.y;
            let points = self.lock(place, chances, &tuft, mark);
            return (points, (place.colour * shade).to_array());
        };
        let under = kind.x >= loose;
        let dyed = if under {
            self.tinted(place.colour)
        } else {
            place.colour
        };
        let points = self.single(place, chances, &curl, mark.z);
        (points, (dyed * curl.shade).to_array())
    }

    pub(super) fn middle(&self, place: &Place) -> Points {
        let half = Vec3::splat(0.5);
        let tuft = nearest(place.at / self.tuft, place.normal);
        let middle = Chances([half, half.with_z(0.0), half]);
        self.lock(place, &middle, &tuft, hash(tuft.cell, 911))
    }

    pub(super) fn tinted(&self, dye: Vec3) -> Vec3 {
        let dyed = (dye * Vec3::from(self.tint)).min(Vec3::ONE);
        (dyed * WHOLE + 0.5).floor() / WHOLE
    }

    fn lock(&self, place: &Place, chances: &Chances, tuft: &Tuft, mark: Vec3) -> Points {
        let Chances([kind, own, more]) = chances;
        let [open, tilt, height] = hash(tuft.cell, 912).to_array();
        let [size, twist, splay] = hash(tuft.cell, 913).to_array();
        let (normal, comb) = (place.normal, tuft.lean);
        let flat = normal.cross(comb);
        let (sin, cos) = (self.stand * (0.10 + 1.05 * tilt)).sin_cos();
        let raised = flat * cos + normal * sin;
        let over = comb.cross(raised);
        let inward = (tuft.to - normal * tuft.to.dot(normal)) * self.tuft * place.length;
        let long = self.length * (0.55 + 0.70 * size) * place.length * (0.82 + 0.25 * own.x);
        let hand = hand(mark.z);
        let turn = hand * self.curl * (0.55 + 0.75 * tuft.bend) * (1.0 + 0.10 * (more.y - 0.5));
        let wave = hand * (0.7 + 0.8 * tuft.bend);
        let pitch = (twist - 0.5) * 0.45 * long;
        let lift = self.stand * long * (0.24 + 0.18 * height);
        let round = (more.x * TAU).sin_cos();
        let far = own.z.sqrt() * self.lock * place.length * (0.65 + 0.7 * size);
        let thick = 0.5 * self.width * (0.7 + 0.6 * kind.y);
        let mut ring = Vec3::ZERO;
        std::array::from_fn(|slot| {
            let s = along(slot);
            let angle = if open < self.waves {
                wave * (TAU * (0.55 + 0.6 * twist) * s + 0.8).sin()
            } else {
                turn * s.powf(0.75 + 0.8 * splay)
            };
            let (sin, cos) = angle.sin_cos();
            let near = (2.5 * s).min(1.0);
            let swell = 0.55 + 0.45 * (s * TAU * 0.5).sin();
            let spread = far * near * (swell + self.splay * splay * s.powi(3));
            let outward = raised * cos - comb * sin;
            let bundle = outward * (spread * round.1) + over * (spread * round.0 + pitch * s);
            let gather = inward * (self.clump * risen(near));
            let at = place.at + gather + normal * (lift * risen(s)) + ring + bundle;
            ring += (comb * cos + raised * sin) * (long / float(POINTS - 1));
            at.extend(thick * (1.0 - 0.5 * s * s)).to_array()
        })
    }

    fn single(&self, place: &Place, chances: &Chances, curl: &Curl, phase: f32) -> Points {
        let Chances([kind, _, more]) = chances;
        let normal = place.normal;
        let any = if normal.y.abs() > 0.94 {
            Vec3::Z
        } else {
            Vec3::NEG_Y
        };
        let across = normal.cross(any).normalize_or(Vec3::X);
        let (sin, cos) = (kind.z * TAU).sin_cos();
        let comb = across * sin + across.cross(normal) * cos;
        let side = normal.cross(comb);
        let long = curl.long * place.length;
        let thick = 0.5 * self.width * curl.fine * (0.7 + 0.6 * kind.y);
        let mut lie = Vec3::ZERO;
        std::array::from_fn(|slot| {
            let s = along(slot);
            let up = long * curl.rise * risen(s) * (1.0 - 0.25 * s);
            let wild = curl.frizz * long * s.min(0.6);
            let ahead = comb * (wild * (9.0 * s + 40.0 * more.x).sin());
            let aside = side * (wild * (8.0 * s + 40.0 * more.y).cos());
            let at = place.at + normal * up + lie + ahead + aside;
            let (sin, cos) = (curl.turn * s + curl.sway * (TAU * (s + phase)).sin()).sin_cos();
            lie += (comb * cos + side * sin) * (long / float(POINTS - 1));
            at.extend(thick * (1.0 - 0.5 * s * s)).to_array()
        })
    }
}
