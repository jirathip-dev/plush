use super::code::Code;
use super::inputs::figure_values;
use super::program::{Program, Step, fold};
use super::resolve::ResolvedBody;
use super::sample::{BodyChannels, BodySample, FAR, Surface};
use super::value::{Lanes, Value};
use crate::rig::PlushRigSkeleton;
use crate::types::PlushPalette;
use std::sync::OnceLock;

/// A body in one pose: all that does not depend on the point is worked out once, for many samples.
#[derive(Debug, Clone)]
pub struct PosedBody<'a> {
    body: &'a ResolvedBody,
    slots: Vec<Option<Lanes>>,
    steps: Vec<Step>,
    parts: Vec<usize>,
    near: Code,
    paints: Vec<OnceLock<Code>>,
}

impl ResolvedBody {
    pub(crate) fn posed(
        &self,
        skeleton: &PlushRigSkeleton,
        palette: &PlushPalette,
        channels: &BodyChannels,
    ) -> PosedBody<'_> {
        PosedBody::new(self, &figure_values(skeleton, palette, channels))
    }
}

impl<'a> PosedBody<'a> {
    pub(crate) fn new(body: &'a ResolvedBody, values: &[Value]) -> Self {
        let mut slots = body.program.slots.clone();
        for (slot, value) in slots.iter_mut().skip(1).zip(values) {
            *slot = Some(value.lanes());
        }
        let steps = fold(&body.program.steps, &mut slots);
        let parts: Vec<usize> = (0..body.program.parts.len()).collect();
        Self {
            near: near(&body.program, &steps, &slots, &parts),
            paints: vec![OnceLock::new(); body.program.paints.len()],
            body,
            slots,
            steps,
            parts,
        }
    }

    /// The parts of one material alone, by its index.
    #[must_use]
    pub fn only(&self, material: usize) -> Self {
        let own = |i: &usize| self.material(*i) == Some(material);
        let parts: Vec<usize> = self.parts.iter().copied().filter(own).collect();
        Self {
            near: near(&self.body.program, &self.steps, &self.slots, &parts),
            parts,
            ..self.clone()
        }
    }

    /// The distance at `p` (figure space), with no paint worked out.
    #[must_use]
    pub fn distance(&self, p: [f32; 3]) -> f32 {
        let nearer = |best: f32, d: Lanes| if d[0] < best { d[0] } else { best };
        self.near.fold(p, FAR, nearer)
    }

    /// The distance, winning part and surface at `p` (figure space).
    #[must_use]
    pub fn sample(&self, p: [f32; 3]) -> BodySample {
        let start = (FAR, None, 0);
        let (distance, part, _) = self.near.fold(p, start, |(best, part, i), d| {
            if d[0] < best {
                (d[0], Some(i), i + 1)
            } else {
                (best, part, i + 1)
            }
        });
        let part = part.and_then(|i| self.material(*self.parts.get(i)?));
        BodySample {
            distance,
            part,
            surface: part.map_or_else(Surface::default, |m| self.paint(m, p)),
        }
    }

    fn material(&self, part: usize) -> Option<usize> {
        self.body.parts.get(part).map(|p| p.material)
    }

    fn paint(&self, material: usize, p: [f32; 3]) -> Surface {
        let paints = &self.body.program.paints;
        let (Some(paint), Some(code)) = (paints.get(material), self.paints.get(material)) else {
            return Surface::default();
        };
        let code = code.get_or_init(|| {
            let mut slots = self.slots.clone();
            let mut steps = self.steps.clone();
            steps.extend(fold(&paint.steps, &mut slots));
            Code::new(&steps, &slots, &paint.surface)
        });
        let start = ([Lanes::default(); 6], 0);
        let (fields, _) = code.fold(p, start, |(mut fields, i), value| {
            if let Some(field) = fields.get_mut(i) {
                *field = value;
            }
            (fields, i + 1)
        });
        Surface::from_lanes(fields)
    }
}

fn near(program: &Program, steps: &[Step], slots: &[Option<Lanes>], parts: &[usize]) -> Code {
    let distance = |i: &usize| program.parts.get(*i).copied();
    let distances: Vec<_> = parts.iter().filter_map(distance).collect();
    Code::new(steps, slots, &distances)
}
