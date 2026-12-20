use loom_procgen::Sdf;
use loom_render::Vec3;
use plushspec::{BodyChannels, Plush, PlushRigSkeleton, ResolvedBody, Surface};

const BLINK_REACH: f32 = 0.25;
const LEAST_STEP: f32 = 0.002;
const STEP: f32 = 0.002;

/// A capsule from the hips bone to the head bone, smooth-joined into the material that holds both.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Neck {
    pub radius: f32,
    pub blend: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Bridge {
    pub(crate) from: Vec3,
    pub(crate) to: Vec3,
    pub(crate) neck: Neck,
}

/// A plush's body in one skeleton as the field loom's baker meshes: its paint and blink in the colour.
#[derive(Clone, Debug)]
pub struct Figure<'a> {
    plush: &'a Plush,
    body: ResolvedBody,
    skeleton: &'a PlushRigSkeleton,
    open: &'a BodyChannels,
    shut: &'a BodyChannels,
    bridge: Option<Bridge>,
}

impl<'a> Figure<'a> {
    /// The whole body in `skeleton` with `channels`, eyes open and shut alike.
    #[must_use]
    pub fn new(
        plush: &'a Plush,
        skeleton: &'a PlushRigSkeleton,
        channels: &'a BodyChannels,
    ) -> Self {
        Self::part(plush, plush.body().clone(), skeleton, [channels, channels])
    }

    pub(crate) fn part(
        plush: &'a Plush,
        body: ResolvedBody,
        skeleton: &'a PlushRigSkeleton,
        [open, shut]: [&'a BodyChannels; 2],
    ) -> Self {
        Self {
            plush,
            body,
            skeleton,
            open,
            shut,
            bridge: None,
        }
    }

    pub(crate) fn bridged(self, bridge: Option<Bridge>) -> Self {
        Self { bridge, ..self }
    }

    fn at(&self, p: Vec3, channels: &BodyChannels) -> f32 {
        let d = self
            .body
            .sample(
                p.to_array(),
                self.skeleton,
                &self.plush.spec().palette,
                channels,
            )
            .map_or(f32::MAX, |s| s.distance);
        match self.bridge {
            Some(b) => plushspec::smin(d, capsule(p, b.from, b.to, b.neck.radius), b.neck.blend),
            None => d,
        }
    }

    /// The painted surface at `p`, the default where the body cannot be sampled.
    #[must_use]
    pub fn surface(&self, p: Vec3) -> Surface {
        self.body
            .sample(
                p.to_array(),
                self.skeleton,
                &self.plush.spec().palette,
                self.open,
            )
            .map_or_else(|_| Surface::default(), |s| s.surface)
    }

    fn still(&self, p: Vec3) -> f32 {
        let n = gradient(|q| self.distance(q), p);
        let mut t = 0.0;
        while t < BLINK_REACH {
            let d = self.at(p - n * t, self.shut);
            if d <= STEP * 0.1 {
                break;
            }
            t += d.max(LEAST_STEP);
        }
        1.0 - t.min(BLINK_REACH) / BLINK_REACH
    }
}

impl Sdf for Figure<'_> {
    fn distance(&self, p: Vec3) -> f32 {
        self.at(p, self.open)
    }

    fn colour(&self, p: Vec3) -> [f32; 4] {
        let [r, g, b] = self.surface(p).alb;
        [r, g, b, self.still(p)]
    }
}

fn gradient(field: impl Fn(Vec3) -> f32, p: Vec3) -> Vec3 {
    let d = |o: Vec3| field(p + o) - field(p - o);
    Vec3::new(d(Vec3::X * STEP), d(Vec3::Y * STEP), d(Vec3::Z * STEP)).normalize_or(Vec3::Y)
}

fn capsule(at: Vec3, from: Vec3, to: Vec3, radius: f32) -> f32 {
    let along = to - from;
    let off = at - from;
    let share = (off.dot(along) / along.dot(along).max(f32::EPSILON)).clamp(0.0, 1.0);
    (off - along * share).length() - radius
}
