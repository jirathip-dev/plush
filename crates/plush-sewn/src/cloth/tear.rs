use loom_render::Vec3;

use super::cut::{Garment, Past};
use crate::count::noise;
use crate::form::tape::Fit;

const DEEP: f32 = 0.11;
const PROUD: f32 = 0.25;

impl Garment {
    pub(super) fn tear(&self, fit: &Fit, p: Vec3) -> f32 {
        let unit = fit.tape.unit;
        let tongue = noise(p * (13.0 / unit)) * 0.7 + noise(p * (31.0 / unit)) * 0.3;
        self.ragged * (tongue - PROUD) * DEEP * unit
    }

    pub(super) fn past_tears(&self, fit: &Fit, p: Vec3) -> Option<f32> {
        let deepest = self.ragged * (1.0 - PROUD) * DEEP * fit.tape.unit;
        let past = self.past(fit, p)?;
        Some(Past::most(Past {
            open: past.open + deepest,
            ..past
        }))
    }
}
