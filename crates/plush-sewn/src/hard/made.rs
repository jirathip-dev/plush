use loom_render::{Mat4, Skin, Vec3};
use plushspec::PlushRigPose;

use crate::count::{finite, float};
use crate::doll::Doll;
use crate::form::joints::{Frames, joint};
use crate::form::weigh::skin;
use crate::needle::goods::Goods;
use crate::needle::kit::{Bead, Spot};
use crate::pattern::Bone;
use crate::stuff::Stuff;
use plush_loom::Look;

/// A stiff piece in its own cloth or metal.
#[derive(Clone, Copy, Debug)]
pub struct Prop {
    made: &'static Made,
    pub stuff: Stuff,
    pub trim: Stuff,
    /// Its size, 1 as made for the wearer.
    pub size: f32,
}

type Ball = fn(&Doll) -> (Vec3, f32);
type Sits = fn(&Doll, f32) -> Seat;

#[derive(Debug)]
pub(super) struct Made {
    pub(super) name: &'static str,
    pub(super) sew: fn(&Doll, &mut Goods, &Prop, f32, bool),
    pub(super) flattens: Option<Ball>,
    pub(super) sits: Option<Sits>,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Seat {
    pub(super) at: Vec3,
    pub(super) up: Vec3,
    pub(super) wide: f32,
}

impl Seat {
    pub(crate) fn squeezes(&self, p: Vec3) -> f32 {
        let off = p - self.at;
        let high = off.dot(self.up);
        high.min(self.wide - (off - self.up * high).length())
    }
}

impl PartialEq for Prop {
    fn eq(&self, other: &Self) -> bool {
        self.made.name == other.made.name
            && (self.stuff, self.trim) == (other.stuff, other.trim)
            && self.size.to_bits() == other.size.to_bits()
    }
}

impl Prop {
    pub(super) const fn of(made: &'static Made, stuff: Stuff, trim: Stuff) -> Self {
        Self {
            made,
            stuff,
            trim,
            size: 1.0,
        }
    }

    #[must_use]
    pub const fn sized(self, size: f32) -> Self {
        Self { size, ..self }
    }

    pub(crate) fn sew(&self, doll: &Doll, goods: &mut Goods, near: bool) {
        (self.made.sew)(doll, goods, self, self.whole_size(), near);
    }

    fn whole_size(&self) -> f32 {
        finite(self.size, 1.0).clamp(0.2, 4.0)
    }

    pub(crate) fn sits(&self, doll: &Doll) -> Option<Seat> {
        self.made.sits.map(|sits| sits(doll, self.whole_size()))
    }

    pub(crate) fn flattens(&self, doll: &Doll, p: Vec3) -> bool {
        let ball = self.made.flattens.map(|ball| ball(doll));
        ball.is_some_and(|(at, round)| at.distance(p) < round)
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Stand {
    pub(super) at: Vec3,
    pub(super) aside: Vec3,
    pub(super) up: Vec3,
    pub(super) out: Vec3,
}

impl Stand {
    fn moved(self, by: Mat4) -> Self {
        let turned = |v: Vec3| by.transform_vector3(v).normalize_or(Vec3::Y);
        Self {
            at: by.transform_point3(self.at),
            aside: turned(self.aside),
            up: turned(self.up),
            out: turned(self.out),
        }
    }

    pub(super) fn place(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.at + self.aside * x + self.up * y + self.out * z
    }

    pub(super) fn towards(&self, v: Vec3) -> Vec3 {
        self.aside * v.x + self.up * v.y + self.out * v.z
    }

    pub(super) fn spot(&self, skin: Skin) -> Spot {
        Spot {
            at: self.at,
            aside: self.aside,
            up: self.out,
            ahead: self.up,
            wide: [1.0, 1.0],
            skin,
        }
    }
}

pub(super) fn guard(doll: &Doll) -> (Stand, Skin) {
    let pose = PlushRigPose {
        view: 0.0,
        ..PlushRigPose::default()
    };
    let idle = Frames::of(&doll.pattern, &pose, &Look::default());
    let fore = idle.bone(Bone::Fore, false);
    let shape = &doll.tape.shape;
    let out = Vec3::new(-0.62, 0.05, 0.78).normalize_or(Vec3::Z);
    let grip = fore.transform_point3(Vec3::Y * (-0.80 * doll.pattern.rig.forearm));
    let aside = Vec3::Y.cross(out).normalize_or(Vec3::X);
    let stand = Stand {
        at: grip + out * (shape.paw.size.x * 0.5 + 0.075 * doll.field.unit),
        aside,
        up: out.cross(aside),
        out,
    };
    let back = doll.rest.bone(Bone::Fore, false) * fore.inverse();
    (stand.moved(back), skin([(joint(Bone::Fore, false), 1.0)]))
}

pub(super) fn rim(spot: &Spot, round: f32, thick: f32, count: usize) -> Vec<Bead> {
    let bead = |i: usize| {
        let (s, c) = (float(i) / float(count) * std::f32::consts::TAU).sin_cos();
        Bead {
            at: spot.at + (spot.aside * s + spot.ahead * c) * round,
            up: spot.up,
            round: thick,
            skin: spot.skin,
        }
    };
    (0..count).map(bead).collect()
}

#[cfg(test)]
pub(super) fn made(prop: &Prop) -> Goods {
    let body = crate::pattern::Build::default().pattern(prop.stuff);
    let mut goods = Goods::default();
    prop.sew(&Doll::new(&body), &mut goods, true);
    goods
}
