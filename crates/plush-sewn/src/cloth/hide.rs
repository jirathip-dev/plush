use loom_render::Vec3;

use super::cut::{Garment, Past, TUCK};
use crate::count::slot;
use crate::form::field::slope;
use crate::form::tape::Fit;

const SHUT: f32 = 0.010;
const SLANT: f32 = 0.5;
const STEPS: usize = 12;
const NEXT: f32 = 0.004;
const UNDER: f32 = 0.008;
const RIM: f32 = 0.02;
const HEM: f32 = 0.016;
const SPREAD: f32 = 1.5;

pub(crate) fn hidden(worn: &[Garment], fit: &Fit, p: Vec3) -> bool {
    let covered = worn.iter().any(|garment| garment.covers(fit, p));
    covered && !worn.iter().any(|garment| garment.keeps(fit, p))
}

pub(crate) fn left_out(hidden: &[bool], tri: [u32; 3]) -> bool {
    let hidden = |corner: u32| hidden.get(slot(corner)).copied().unwrap_or(false);
    tri.into_iter().all(hidden)
}

impl Garment {
    pub(crate) fn covers(&self, fit: &Fit, p: Vec3) -> bool {
        self.presses(fit, p) && self.cloth(fit, p) < 0.0 && self.shuts(fit, p)
    }

    pub(crate) fn squeezes(&self, fit: &Fit, p: Vec3) -> f32 {
        let unit = fit.tape.unit;
        let [out, steep] = self.beyond(fit, p, RIM * unit);
        let free = SPREAD * out.max(0.0) / steep;
        self.cloth(fit, p) + self.lining(unit) + UNDER * unit - free
    }

    pub(crate) fn off_cloth(&self, fit: &Fit, p: Vec3) -> f32 {
        let unit = fit.tape.unit;
        let out = self.cloth(fit, p);
        let off = out.max(-out - self.lining(unit));
        let [past, steep] = self.beyond(fit, p, 0.0);
        let past = past / steep;
        let far = if off.min(past) > 0.0 {
            off.hypot(past)
        } else {
            off.max(past)
        };
        far - HEM * unit
    }

    fn beyond(&self, fit: &Fit, p: Vec3, rim: f32) -> [f32; 2] {
        let past = |p: Vec3| self.past(fit, p).map_or(-1.0, Past::most);
        let out = past(p) - rim;
        if out <= 0.0 {
            return [out, 1.0];
        }
        let h = NEXT * fit.tape.unit;
        let rise = |by: Vec3| past(p + by * h) - past(p - by * h);
        let steep = Vec3::new(rise(Vec3::X), rise(Vec3::Y), rise(Vec3::Z)).length() / (2.0 * h);
        [out, steep.max(1.0)]
    }

    pub(crate) fn keeps(&self, fit: &Fit, p: Vec3) -> bool {
        self.cut.keeps.is_some_and(|keeps| keeps(fit, p))
    }

    fn presses(&self, fit: &Fit, p: Vec3) -> bool {
        self.within(fit, p, TUCK) && self.under(fit, p)
    }

    pub(super) fn tucks(&self, fit: &Fit, p: Vec3) -> bool {
        let proud = || self.within(fit, p, 0.0) && self.under(fit, p) && self.cloth(fit, p) > 0.0;
        proud() || self.presses(fit, p) && self.shuts(fit, p)
    }

    fn within(&self, fit: &Fit, p: Vec3, deep: f32) -> bool {
        let past = self.past_tears(fit, p);
        past.is_some_and(|past| past < -deep * fit.tape.unit)
    }

    fn shuts(&self, fit: &Fit, p: Vec3) -> bool {
        let out = slope(p, NEXT * fit.tape.unit, |p| fit.field.distance(p));
        let side = out.any_orthonormal_vector() * SLANT;
        let up = out.cross(side);
        let ways = [Vec3::ZERO, side, up, -side, -up];
        ways.into_iter().all(|by| {
            let at = self.leaves(fit, p, (out + by).normalize_or(out));
            self.within(fit, at, SHUT) && self.under(fit, at)
        })
    }

    fn leaves(&self, fit: &Fit, from: Vec3, along: Vec3) -> Vec3 {
        let unit = fit.tape.unit;
        let mut at = from;
        for _ in 0..STEPS {
            let deep = -self.cloth(fit, at);
            if deep <= NEXT * 0.25 * unit {
                break;
            }
            at += along * deep.max(NEXT * unit);
        }
        at
    }

    pub(super) fn off(&self, fit: &Fit, p: Vec3) -> f32 {
        let own = fit.field.off(p, |kept| kept.whole(self.cut.on));
        own - fit.field.off(p, |kept| kept.others(self.cut.on))
    }

    pub(super) fn under(&self, fit: &Fit, p: Vec3) -> bool {
        self.off(fit, p) <= 0.0
    }
}
