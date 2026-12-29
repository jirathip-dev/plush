use loom_render::Vec3;

use super::cut::{Garment, Hung};
use super::lap::{Bead, beads};
use crate::count::{float, mix, step, whole};
use crate::doll::Doll;
use crate::form::field::hit;
use crate::pattern::{Bone, Piece};

pub(crate) const ROWS: usize = 4;
pub(super) const TORN: f32 = 0.4;
const SPOKES: usize = 24;
const LEVELS: usize = 8;
pub(super) const TAU: f32 = std::f32::consts::TAU;

#[derive(Clone, Debug)]
pub(crate) struct Drape {
    pub(crate) garment: Garment,
    middle: Vec3,
    pub(crate) long: f32,
    span: [f32; 2],
    closed: bool,
    pub(crate) columns: usize,
    out: Vec<[f32; LEVELS + 1]>,
    pub(super) beads: Vec<Bead>,
    pub(crate) first: usize,
}

impl Drape {
    pub(crate) fn new(
        doll: &Doll,
        garment: &Garment,
        columns: usize,
        first: usize,
    ) -> Option<Self> {
        let Hung { span, collar, .. } = garment.cut.hung?;
        let unit = doll.field.unit;
        let hips = doll.field.frame(Bone::Hips);
        let middle = hips.transform_point3(doll.tape.shape.torso.at);
        let lift = garment.lift() * unit;
        let bones = lies_on(doll, collar);
        let on = |piece: &Piece| !piece.loose && bones.contains(&piece.bone);
        let reach = |bearing: f32, y: f32| {
            let dir = Vec3::new(bearing.sin(), 0.0, bearing.cos());
            let from = middle.with_y(y) + dir * (2.0 * unit);
            let on = hit(from, -dir, 2.0 * unit, |p| doll.field.from(p, on));
            on.map(|at| (at - middle.with_y(y)).dot(dir))
        };
        let top = if collar {
            doll.nape(garment)
        } else {
            doll.tape.waist
        };
        let long = garment.length * (top - 0.01 * unit);
        let spoke = |i: usize| {
            let bearing = float(i) / float(SPOKES) * TAU;
            let mut wide = 0.0_f32;
            std::array::from_fn(|level| {
                let t = float(level) / float(LEVELS);
                let body = reach(bearing, top - long * t).map_or(0.0, |far| far + lift);
                wide = wide.max(body);
                let t = (float(level) - 0.5) / float(LEVELS);
                let fall = long / float(LEVELS) * garment.flare * step(0.02, 0.38, t);
                wide += if level > 0 { fall } else { 0.0 };
                wide
            })
        };
        let under: &[Bone] = if collar { &[Bone::Shin] } else { bones };
        let out: Vec<[f32; LEVELS + 1]> = (0..SPOKES).map(spoke).collect();
        Some(Self {
            garment: *garment,
            middle: middle.with_y(top),
            long,
            span,
            closed: span[0] <= 0.0,
            columns,
            out: evened(out),
            beads: beads(doll, under, top),
            first,
        })
    }

    pub(crate) fn collar(&self) -> bool {
        self.garment.cut.hung.is_some_and(|hung| hung.collar)
    }

    pub(crate) fn shades(&self, p: Vec3) -> bool {
        let off = p - self.middle;
        let bearing = off.x.atan2(off.z).rem_euclid(TAU);
        let within = (self.span[0]..=self.span[1]).contains(&bearing);
        within && off.y < 0.07 * self.long && off.y > -self.long
    }

    pub(crate) fn pressed(&self, p: Vec3) -> f32 {
        if self.shades(p) {
            0.4 * step(0.35, 0.95, (self.middle.y - p.y) / self.long.max(1e-3))
        } else {
            1.0
        }
    }

    pub(super) fn hides(&self, p: Vec3, inner: &Self) -> bool {
        let off = p - self.middle;
        let bearing = off.x.atan2(off.z).rem_euclid(TAU);
        let inside = bearing > self.span[0] + 0.30 && bearing < self.span[1] - 0.30;
        let within = self.closed || inside;
        let least = 0.96 - TORN * self.garment.ragged;
        !self.collar() && within && inner.long < self.long * least
    }

    pub(crate) const fn closed(&self) -> bool {
        self.closed
    }

    pub(crate) const fn joints(&self) -> usize {
        self.columns * ROWS
    }

    pub(crate) fn slot(&self, column: usize, row: usize) -> usize {
        self.first + column.min(self.columns - 1) * ROWS + row.clamp(1, ROWS) - 1
    }

    pub(super) fn bearing(&self, u: f32) -> f32 {
        mix(self.span[0], self.span[1], u)
    }

    pub(crate) fn share(&self, column: usize) -> f32 {
        let parts = if self.closed {
            self.columns
        } else {
            self.columns - 1
        };
        float(column) / float(parts)
    }

    pub(crate) fn place(&self, u: f32, t: f32) -> Vec3 {
        let bearing = self.bearing(u);
        let turn = bearing.rem_euclid(TAU) / TAU * float(SPOKES);
        let (i, level) = (whole(turn, SPOKES - 1), t * float(LEVELS));
        let row = whole(level, LEVELS - 1);
        let own = |i: usize| {
            let spoke = self.out.get(i % SPOKES);
            let at = |j: usize| spoke.and_then(|s| s.get(j)).copied().unwrap_or(0.0);
            mix(at(row), at(row + 1), level - float(row))
        };
        let far = mix(own(i), own(i + 1), turn - float(i));
        let dir = Vec3::new(bearing.sin(), 0.0, bearing.cos());
        self.middle + dir * far - Vec3::Y * (self.long * t)
    }

    pub(super) fn tucked(&self, doll: &Doll, u: f32) -> Vec3 {
        let unit = doll.field.unit;
        let bearing = self.bearing(u);
        let dir = Vec3::new(bearing.sin(), 0.0, bearing.cos());
        let middle = self.middle + Vec3::Y * (0.055 * unit);
        let on = |piece: &Piece| !piece.loose && piece.bone == Bone::Hips;
        let body = hit(middle + dir * (2.0 * unit), -dir, 2.0 * unit, |p| {
            doll.field.from(p, on)
        });
        let lift = dir * (self.garment.lift() * 0.80 * unit);
        body.map_or_else(|| self.place(u, 0.0), |at| at + lift)
    }

    pub(super) fn deep(&self) -> f32 {
        self.long * 0.05 * (0.4 + self.garment.flare)
    }
}

fn evened(mut out: Vec<[f32; LEVELS + 1]>) -> Vec<[f32; LEVELS + 1]> {
    for _ in 0..3 {
        let old = out.clone();
        let at = |i: usize, j: usize| {
            let spoke = old.get(i % SPOKES).and_then(|spoke| spoke.get(j));
            spoke.copied().unwrap_or(0.0)
        };
        for (i, spoke) in out.iter_mut().enumerate() {
            for (j, far) in spoke.iter_mut().enumerate() {
                let mean = f32::midpoint(at(i + SPOKES - 1, j), at(i + 1, j));
                *far = far.max(mix(*far, mean, 0.5));
            }
        }
    }
    out
}

pub(super) fn held_to(strand: &mut [Vec3], rest: &[Vec3]) {
    for row in 1..strand.len() {
        let long = |all: &[Vec3]| match (all.get(row - 1), all.get(row)) {
            (Some(a), Some(b)) => (*b - *a, *a),
            _ => (Vec3::ZERO, Vec3::ZERO),
        };
        let ((run, from), (was, _)) = (long(strand), long(rest));
        let (now, was) = (run.length(), was.length());
        if now > 1e-5
            && let Some(p) = strand.get_mut(row)
        {
            *p = from + run * (now.clamp(was * 0.6, was * 1.12) / now);
        }
    }
}

pub(super) fn lies_on(doll: &Doll, collar: bool) -> &'static [Bone] {
    let back = doll.pattern.rig.tail_root[2];
    let tail = doll.field.bounds_of(|piece| piece.bone == Bone::Tail);
    let out = back + doll.field.frame(Bone::Hips).w_axis.z - tail[0].z;
    match (collar, out < 0.30 * doll.field.unit) {
        (false, _) => &[Bone::Hips, Bone::Leg, Bone::Shin, Bone::Foot],
        (true, true) => &[Bone::Hips, Bone::Leg, Bone::Shin, Bone::Tail],
        (true, false) => &[Bone::Hips, Bone::Leg, Bone::Shin],
    }
}

impl Doll {
    fn nape(&self, garment: &Garment) -> f32 {
        let unit = self.field.unit;
        let fit = self.fit();
        let head = self.field.frame(Bone::Head).w_axis.truncate();
        for i in 0..60_usize {
            let from = Vec3::new(0.0, head.y - 0.01 * float(i) * unit, head.z - 2.0 * unit);
            let on = hit(from, Vec3::Z, 2.0 * unit, |p| garment.cloth(&fit, p));
            if let Some(at) = on
                && garment
                    .past(&fit, at)
                    .is_some_and(|past| past.open < -0.015 * unit)
            {
                return at.y;
            }
        }
        self.tape.waist
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stuff::Fabric;

    fn skirt(span: [f32; 2], long: f32) -> Drape {
        Drape {
            garment: Garment::tunic(Fabric::FELT.dyed([0.5; 3])),
            middle: Vec3::ZERO,
            long,
            span,
            closed: span[0] <= 0.0,
            columns: 12,
            out: (0..SPOKES).map(|i| [1.0 + float(i); LEVELS + 1]).collect(),
            beads: Vec::new(),
            first: 0,
        }
    }

    #[test]
    fn a_closed_skirt_has_no_seam_in_front() {
        let (over, under) = (skirt([0.0, TAU], 1.0), skirt([0.0, TAU], 0.5));
        let open = skirt([0.17, TAU - 0.17], 1.0);
        for x in [-0.1, -1e-9, 0.0, 1e-9, 0.1] {
            let p = Vec3::new(x, -0.2, 1.0);
            assert!(over.hides(p, &under) && over.shades(p), "{x}");
            assert!(!open.hides(p, &under) && !open.shades(p), "{x}");
        }
        let behind = Vec3::new(0.0, -0.2, -1.0);
        assert!(open.hides(behind, &under) && open.shades(behind));
        assert!(!under.hides(behind, &over));
    }

    #[test]
    fn a_place_just_behind_the_front_is_on_the_first_spoke() {
        let own = skirt([0.0, TAU], 1.0);
        let front = own.place(0.0, 0.5);
        assert!((front.z - 1.0).abs() < 1e-5, "{front}");
        for u in [-1e-9, -1e-12, 1e-9] {
            let at = own.place(u, 0.5);
            assert!(at.distance(front) < 1e-4, "{u}: {at} {front}");
        }
    }
}
