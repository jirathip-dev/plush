use loom_render::{Mat4, Vec3};

use super::made::{Made, Prop, Seat};
use crate::count::{float, mix, step};
use crate::doll::{Doll, Shell};
use crate::form::field::hit;
use crate::form::joints::joint;
use crate::form::weigh::skin;
use crate::needle::goods::Goods;
use crate::needle::kit::{Bead, Kit, Spot};
use crate::pattern::{Bone, Form, Pattern, Piece};
use crate::stuff::Stuff;

const MADE: Made = Made {
    name: "tall hat",
    sew: hat,
    flattens: Some(|doll, size| {
        let (at, round) = crown(doll, size);
        (at, round * 1.45)
    }),
    sits: Some(|doll, size| {
        let up = tilt().transform_vector3(Vec3::Y);
        let ((at, round), unit) = (crown(doll, size), doll.field.unit);
        Seat {
            at: at - up * 2.4 * THICK * unit,
            up,
            wide: round * FITS * brim(size) + CLEAR * unit,
        }
    }),
};

impl Prop {
    /// A brim and a tall soft cone, bent near its tip.
    #[must_use]
    pub const fn tall_hat(stuff: Stuff, trim: Stuff) -> Self {
        Self::of(&MADE, stuff, trim)
    }
}

const BRIM: f32 = 1.62;
const THICK: f32 = 0.012;
const FITS: f32 = 1.10;
const BAND: f32 = FITS * 1.075;
const CLEAR: f32 = 0.02;
const RINGS: usize = 5;
const SPOKES: usize = 32;
const TILT: [f32; 2] = [-0.13, -0.05];

fn brim(size: f32) -> f32 {
    1.0 + (BRIM - 1.0) * size
}

fn tilt() -> Mat4 {
    Mat4::from_rotation_x(TILT[0]) * Mat4::from_rotation_z(TILT[1])
}

fn high(doll: &Doll, hair: Option<&Shell>, [x, z]: [f32; 2]) -> f32 {
    let skull = doll.tape.shape.head.skull;
    let head = doll.field.frame(Bone::Head).w_axis.truncate();
    let from = head + Vec3::new(x, 2.0 * skull.y, z);
    let on = |piece: &Piece| piece.bone == Bone::Head && !piece.loose;
    let at = hit(from, Vec3::NEG_Y, 2.0 * skull.y, |p| {
        let bare = doll.field.from(p, on);
        hair.map_or(bare, |hair| bare.min(hair.off_cap(p)))
    });
    at.map_or(head.y - skull.y, |at| at.y)
}

fn blocky(pattern: &Pattern) -> bool {
    let head = pattern.head().map(|head| head.form);
    matches!(head, Some(Form::Block { .. }))
}

fn under_brim(round: f32, size: f32) -> impl Iterator<Item = [f32; 2]> {
    let ring = move |i: usize| round * mix(BAND, FITS * brim(size), float(i) / float(RINGS));
    let spoke = |i: usize| (float(i) / float(SPOKES) * std::f32::consts::TAU).sin_cos();
    let around = move |far: f32| (0..SPOKES).map(spoke).map(move |(x, z)| [x * far, z * far]);
    (0..=RINGS).map(ring).flat_map(around)
}

fn crown(doll: &Doll, size: f32) -> (Vec3, f32) {
    let shape = &doll.tape.shape.head;
    let half = shape.skull * 0.5;
    let head = doll.field.frame(Bone::Head).w_axis.truncate();
    let eared = doll.pattern.pieces.iter().any(|p| p.bone == Bone::Ear);
    let between = if eared {
        (shape.ear.at.x - shape.ear.size.x * 0.30).max(half.x * 0.4)
    } else {
        half.x
    };
    let round = between
        .clamp(half.x * 0.46, half.x * 0.66)
        .min(half.z * 0.8);
    let eye = &doll.pattern.face.eye;
    let round = if eye.at.y > half.y * 0.6 {
        round.min(eye.at.x - eye.size * 0.95)
    } else {
        round
    };
    let round = round.max(half.x * 0.2);
    let hair = doll.shell();
    let high = |x: f32, z: f32| high(doll, hair.as_ref(), [x, z]);
    let (front, back) = (high(0.0, round * 0.85), high(0.0, -round * 0.95));
    let set = front
        .min(high(round, 0.0))
        .max(back * 0.5 + front * 0.5 - half.y * 0.2);
    let clear = |share: f32| {
        let z = share * round * BRIM;
        high(0.0, z) - z * TILT[0].tan().abs() + 0.022 * doll.field.unit
    };
    let rests = [-1.0, -0.75, 0.75, 1.0].map(clear);
    let up = tilt().transform_vector3(Vec3::Y);
    let under = |[x, z]: [f32; 2]| {
        high(x, z) + (up.x * x + up.z * z) / up.y + 2.0 * THICK * doll.field.unit
    };
    let block = blocky(&doll.pattern).then(|| under_brim(round, size).map(under));
    let rests = rests.into_iter().chain(block.into_iter().flatten());
    (Vec3::new(head.x, rests.fold(set, f32::max), head.z), round)
}

fn hat(doll: &Doll, goods: &mut Goods, prop: &Prop, size: f32, near: bool) {
    let (at, round) = crown(doll, size);
    let own = skin([(joint(Bone::Head, false), 1.0)]);
    let turned = |v: Vec3| tilt().transform_vector3(v);
    let mut spot = Spot::on(at, turned(Vec3::Y), own);
    (spot.aside, spot.ahead) = (turned(Vec3::X), turned(Vec3::Z));
    let hat = Hat {
        spot,
        round: round * FITS,
        tall: doll.tape.shape.head.skull.y * 1.05 * size,
        near,
    };
    let mut kit = Kit {
        goods,
        stuff: prop.stuff,
        nap: 1.0,
    };
    hat.brim(&mut kit, brim(size), THICK * doll.field.unit);
    hat.cone(&mut kit);
    kit.stuff = prop.trim;
    hat.band(&mut kit);
}

struct Hat {
    spot: Spot,
    round: f32,
    tall: f32,
    near: bool,
}

impl Hat {
    const fn sides(&self) -> usize {
        if self.near { 28 } else { 10 }
    }

    fn brim(&self, kit: &mut Kit, wide: f32, thick: f32) {
        let (round, wide) = (self.round, self.round * wide);
        let middle = mix(round, wide, 0.45);
        let rows = [
            [round * 0.9, thick * 1.2],
            [middle, thick * 0.4],
            [wide * 0.97, -thick * 0.4],
            [wide, -thick * 1.2],
            [wide * 0.97, -thick * 2.0],
            [middle, -thick * 1.2],
            [round * 0.94, -thick * 1.4],
            [round * 0.90, -round * 0.7],
        ];
        kit.lathe(&self.spot, &rows, self.sides());
    }

    fn cone(&self, kit: &mut Kit) {
        let (spot, tall) = (&self.spot, self.tall);
        let rings = if self.near { 14 } else { 4 };
        let bead = |i: usize| {
            let t = float(i) / float(rings);
            let bend = step(0.45, 1.0, t) * tall * 0.30;
            let crumple = 1.0 + 0.05 * (t * 21.0).sin() * step(0.2, 0.6, t);
            let up = tall * (t - 0.18 * step(0.55, 1.0, t) * t);
            Bead {
                at: spot.at + spot.aside * (bend * 0.55) + spot.up * up - spot.ahead * bend,
                up: spot.ahead,
                round: self.round * (1.02 - 0.93 * t.powf(0.86)) * crumple,
                skin: spot.skin,
            }
        };
        let beads: Vec<Bead> = (0..=rings).map(bead).collect();
        kit.tube(&beads, self.sides(), false);
    }

    fn band(&self, kit: &mut Kit) {
        let rows = [
            [1.0, 0.30],
            [1.055, 0.27],
            [1.075, 0.16],
            [1.065, 0.05],
            [1.03, 0.02],
        ];
        let round = self.round;
        let rows = rows.map(|[r, h]| [r * round * (1.0 - 0.14 * h * 2.0), h * round * 1.1]);
        kit.lathe(&self.spot, &rows, self.sides());
    }
}

#[cfg(test)]
mod tests {
    use super::super::made::made;
    use super::*;
    use crate::stuff::Fabric;

    #[test]
    fn it_stands_on_the_head() {
        let metal = Fabric::METAL.dyed([0.5; 3]);
        let goods = made(&Prop::tall_hat(metal, metal));
        let mesh = goods.by.values().next();
        let all = mesh.map_or(&[][..], |mesh| &mesh.vertices);
        assert!(!all.is_empty() && all.iter().all(|v| v.at[1] > 0.8));
    }
}
