use super::BodyError;
use super::resolve::ResolvedBody;
use super::value::Lanes;
use crate::rig::PlushRigSkeleton;
use crate::types::PlushPalette;
use std::collections::BTreeMap;

pub(crate) const FAR: f32 = 1e9;

/// The host's channel values (BODY.md §3); unset floats are 0 except the scales and blush size.
#[derive(Debug, Clone, PartialEq)]
pub struct BodyChannels {
    pub floats: BTreeMap<String, f32>,
    pub poke_at: [f32; 3],
    pub look: [f32; 2],
}

impl Default for BodyChannels {
    fn default() -> Self {
        let floats = ["head_scale", "fur_scale", "eye_scale", "blush_size"]
            .iter()
            .map(|n| ((*n).to_string(), 1.0))
            .collect();
        Self {
            floats,
            poke_at: [0.0; 3],
            look: [0.0; 2],
        }
    }
}

/// A painted surface (BODY.md §4).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Surface {
    pub alb: [f32; 3],
    pub spec: f32,
    pub gloss: f32,
    pub wrap: f32,
    pub sheen: f32,
    pub emit: [f32; 3],
}

impl Default for Surface {
    fn default() -> Self {
        Self {
            alb: [0.5; 3],
            spec: 0.0,
            gloss: 8.0,
            wrap: 0.0,
            sheen: 0.0,
            emit: [0.0; 3],
        }
    }
}

/// The figure at one point: distance, winning part (material index) and its surface.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodySample {
    pub distance: f32,
    pub part: Option<usize>,
    pub surface: Surface,
}

impl Surface {
    pub(crate) fn lanes(self) -> [Lanes; 6] {
        [
            self.alb,
            [self.spec; 3],
            [self.gloss; 3],
            [self.wrap; 3],
            [self.sheen; 3],
            self.emit,
        ]
    }

    pub(crate) fn from_lanes([alb, spec, gloss, wrap, sheen, emit]: [Lanes; 6]) -> Self {
        Self {
            alb,
            spec: spec[0],
            gloss: gloss[0],
            wrap: wrap[0],
            sheen: sheen[0],
            emit,
        }
    }
}

impl ResolvedBody {
    /// Evaluates the body at `p` (figure space) for a posed skeleton, palette and channels.
    pub fn sample(
        &self,
        p: [f32; 3],
        skeleton: &PlushRigSkeleton,
        palette: &PlushPalette,
        channels: &BodyChannels,
    ) -> Result<BodySample, BodyError> {
        Ok(self.posed(skeleton, palette, channels).sample(p))
    }
}
