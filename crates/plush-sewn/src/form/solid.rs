use loom_render::{Mat4, Vec3};

use super::field::joined;
use crate::count::mirrored;
use crate::pattern::{Form, Piece};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Solid {
    pub(super) piece: Piece,
    pub(super) world: Mat4,
    pub(super) into: Mat4,
    pub(super) middle: Vec3,
    pub(super) reach: f32,
}

impl Solid {
    pub(crate) fn new(piece: Piece, world: Mat4) -> Self {
        let (middle, reach) = piece.form.reach();
        Self {
            piece,
            world,
            into: world.inverse(),
            middle: world.transform_point3(middle),
            reach: reach * piece.flat.max(1.0),
        }
    }

    pub(super) fn stouter(&self, least: f32) -> Self {
        let piece = self.piece.stouter(least);
        if piece == self.piece {
            return *self;
        }
        let world = self.into.inverse();
        let down = Self::new(piece, world).along(Vec3::NEG_Y);
        let sunk = (down - self.along(Vec3::NEG_Y).max(0.0)).max(0.0);
        Self::new(piece, Mat4::from_translation(Vec3::Y * sunk) * world)
    }

    pub(crate) fn grown(&self, least: f32) -> Option<Self> {
        let own = Piece {
            loose: false,
            ..self.piece
        };
        let piece = own.stouter(least);
        (piece != own).then(|| Self::new(piece, self.into.inverse()))
    }

    pub(crate) fn along(&self, dir: Vec3) -> f32 {
        let world = self.into.inverse();
        let own = world.transpose().transform_vector3(dir);
        let own = own * Vec3::new(1.0, 1.0, self.piece.flat);
        world.w_axis.truncate().dot(dir) + self.piece.form.along(own)
    }

    pub(crate) fn distance(&self, p: Vec3) -> f32 {
        let q = self.into.transform_point3(p);
        let form = self.piece.form;
        let thin = self.piece.flat;
        if (thin - 1.0).abs() <= 1e-3 {
            return form.distance(q);
        }
        let deep = |z: f32| form.distance(Vec3::new(q.x, q.y, z / thin));
        let here = deep(q.z);
        let h = 1e-3;
        let rise = (deep(q.z + h) - here) / h;
        let own = (rise * thin).clamp(-1.0, 1.0);
        here / (1.0 - own * own + rise * rise).sqrt().max(0.2)
    }

    pub(super) fn fold(&self, p: Vec3) -> Vec3 {
        if self.piece.pair {
            p.with_x(p.x.abs())
        } else {
            p
        }
    }

    pub(super) fn met(&self, d: f32, p: Vec3, soft: f32) -> f32 {
        if self.least(p) < d + soft {
            joined(d, self.distance(self.fold(p)), soft)
        } else {
            d
        }
    }

    pub(super) fn joined_to(&self, d: f32, p: Vec3, soft: f32) -> f32 {
        if self.piece.hollow {
            -self.met(-d, p, soft)
        } else {
            self.met(d, p, soft)
        }
    }

    pub(super) fn least(&self, p: Vec3) -> f32 {
        (self.fold(p) - self.middle).length_squared().sqrt() - self.reach
    }

    pub(crate) fn around(&self) -> [Vec3; 2] {
        let round = |at: Vec3| [at - self.reach, at + self.reach];
        let [low, high] = round(self.middle);
        if self.piece.pair {
            let [a, b] = round(mirrored(self.middle));
            [low.min(a), high.max(b)]
        } else {
            [low, high]
        }
    }

    pub(crate) const fn middle(&self) -> Vec3 {
        self.middle
    }

    pub(crate) const fn hollow(&self) -> bool {
        self.piece.hollow
    }
}

pub(crate) fn placed(piece: &Piece) -> Mat4 {
    let [x, y, z] = piece.turn.to_array().map(f32::to_radians);
    Mat4::from_translation(piece.at)
        * Mat4::from_rotation_x(x)
        * Mat4::from_rotation_y(y)
        * Mat4::from_rotation_z(z)
}

impl Piece {
    pub(crate) fn sound(&self) -> bool {
        self.at.is_finite()
            && self.turn.is_finite()
            && self.blend.is_finite()
            && self.flat.is_finite()
            && self.flat > 0.0
            && self.form.sound()
    }

    pub(super) fn stouter(self, least: f32) -> Self {
        if self.loose || self.hollow {
            return self;
        }
        let size = Vec3::new(2.0, 2.0, 2.0 / self.flat) * least;
        let thick = |ends: [f32; 2]| {
            let [from, end] = ends.map(|round| round.max(least));
            ([from, end], self.flat.max(least / from.max(end)))
        };
        let kept = |to: Vec3, flat: f32| to * Vec3::new(1.0, 1.0, self.flat / flat);
        let (form, flat) = match self.form {
            Form::Ball(own) if own.min_element() > 0.0 => (Form::Ball(own.max(size)), self.flat),
            Form::Block { size: own, round } if own.min_element() > 0.0 => {
                let size = own.max(size);
                (Form::Block { size, round }, self.flat)
            }
            Form::Bar { to, from, end } if from.max(end) > 0.0 => {
                let ([from, end], flat) = thick([from, end]);
                let to = kept(to, flat);
                (Form::Bar { to, from, end }, flat)
            }
            Form::Pin { to, from, end } if from.max(end) > 0.0 => {
                let ([from, end], flat) = thick([from, end]);
                let to = kept(to, flat);
                (Form::Pin { to, from, end }, flat)
            }
            form => (form, self.flat),
        };
        Self { form, flat, ..self }
    }
}

pub(crate) fn ellipsoid(p: Vec3, half: Vec3) -> f32 {
    let near = (p / half).length_squared().sqrt();
    let steep = (p / (half * half)).length_squared().sqrt();
    if steep < 1e-6 {
        return -half.min_element();
    }
    near * (near - 1.0) / steep
}

fn cone(p: Vec3, to: Vec3, from: f32, end: f32) -> f32 {
    let long = to.length_squared();
    let taper = from - end;
    let slope = long - taper * taper;
    if slope <= 1e-9 {
        return (p.length() - from).min((p - to).length() - end);
    }
    let along = p.dot(to);
    let past = along - long;
    let aside = (p * long - to * along).length_squared();
    let (y2, z2) = (along * along * long, past * past * long);
    let k = taper.signum() * taper * taper * aside;
    if past.signum() * slope * z2 > k {
        return (aside + z2).sqrt() / long - end;
    }
    if along.signum() * slope * y2 < k {
        return (aside + y2).sqrt() / long - from;
    }
    ((aside * slope / long).sqrt() + along * taper) / long - from
}

impl Form {
    pub(crate) fn distance(self, p: Vec3) -> f32 {
        match self {
            Self::Ball(size) => ellipsoid(p, size * 0.5),
            Self::Bar { to, from, end } => cone(p, to, from, end),
            Self::Pin { to, from, end } => cone(p, to, from, from).min((p - to).length() - end),
            Self::Block { size, round } => {
                let q = p.abs() - size * 0.5 + Vec3::splat(round);
                q.max(Vec3::ZERO).length() + q.max_element().min(0.0) - round
            }
        }
    }

    pub(crate) fn hull(self) -> Self {
        match self {
            Self::Pin { to, from, end } => Self::Bar {
                to,
                from,
                end: end.max(from),
            },
            form => form,
        }
    }

    pub(crate) fn along(self, v: Vec3) -> f32 {
        match self.hull() {
            Self::Ball(size) => (size * 0.5 * v).length(),
            Self::Bar { to, from, end } | Self::Pin { to, from, end } => {
                let long = v.length();
                (from * long).max(to.dot(v) + end * long)
            }
            Self::Block { size, round } => {
                let flat = (size * 0.5 - Vec3::splat(round)).max(Vec3::ZERO);
                flat.dot(v.abs()) + round * v.length()
            }
        }
    }

    pub(crate) fn sound(self) -> bool {
        let finite = match self {
            Self::Ball(size) => size.is_finite(),
            Self::Bar { to, from, end } | Self::Pin { to, from, end } => {
                to.is_finite() && from.is_finite() && end.is_finite()
            }
            Self::Block { size, round } => size.is_finite() && round.is_finite(),
        };
        let (_, reach) = self.reach();
        finite && reach.is_finite() && reach > 0.0
    }

    pub(crate) fn reach(self) -> (Vec3, f32) {
        match self {
            Self::Ball(size) => (Vec3::ZERO, size.max_element() * 0.5),
            Self::Bar { to, from, end } | Self::Pin { to, from, end } => {
                (to * 0.5, to.length() * 0.5 + from.max(end))
            }
            Self::Block { size, .. } => (Vec3::ZERO, size.length() * 0.5),
        }
    }
}

#[cfg(test)]
mod bounds;
#[cfg(test)]
mod knobs;
#[cfg(test)]
mod stout;
#[cfg(test)]
pub(super) mod tests;
