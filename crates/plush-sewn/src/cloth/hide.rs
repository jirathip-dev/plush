use loom_render::Vec3;

use super::cut::{Garment, TUCK};
use crate::form::field::slope;
use crate::form::tape::Fit;
use crate::pattern::Piece;

const SHUT: f32 = 0.010;
const SLANT: f32 = 0.5;
const STEPS: usize = 12;
const NEXT: f32 = 0.004;

impl Garment {
    pub(crate) fn covers(&self, fit: &Fit, p: Vec3) -> bool {
        self.presses(fit, p) && self.cloth(fit, p) < 0.0 && self.shuts(fit, p)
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
        let off = |piece: &Piece| !self.worn_on(piece) && !piece.loose;
        fit.field.from(p, |piece| self.worn_on(piece)) - fit.field.from(p, off)
    }

    pub(super) fn under(&self, fit: &Fit, p: Vec3) -> bool {
        self.off(fit, p) <= 0.0
    }
}
