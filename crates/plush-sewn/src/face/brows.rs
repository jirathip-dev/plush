use loom_render::{Mat4, Vec3};

use crate::count::{float, mix};
use crate::face::mask::{Anchor, Mask, Part, axes, mirrored_anchor};
use crate::face::moves::about;
use crate::form::field::slope;
use crate::pattern::BrowMark;
use plush_loom::Face;

const SET: f32 = 0.4;
const RAISED: f32 = 0.096;
const LOWERED: f32 = 0.036;
const WORRIED: f32 = 0.036;
const SCOWLED: f32 = 0.042;
const HIGHEST: f32 = 0.068;
const TILTS: usize = 5;
const RISES: usize = 16;
const EASED: usize = 8;
const PROUD: f32 = 0.6;
const TURNED: f32 = 0.20;
const BACKED: f32 = 0.05;
const BARE: f32 = -0.48;
const NO_WORSE: f32 = 2e-4;
const LIFT: Hold = Hold {
    gap: 0.017,
    edge: 0.38,
};
const TOP: Hold = Hold {
    gap: 0.010,
    edge: 0.50,
};

#[derive(Clone, Copy, Debug)]
struct Hold {
    gap: f32,
    edge: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Top {
    onto: Vec3,
    out: Vec3,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Span {
    knit: f32,
    lean: f32,
    low: f32,
    rise: f32,
    top: Top,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Climb {
    at: [Span; TILTS],
}

pub(super) struct Forehead<'a> {
    pub(super) unit: f32,
    pub(super) pile: f32,
    pub(super) face: &'a dyn Fn(Vec3) -> f32,
    pub(super) hair: &'a dyn Fn(Vec3) -> f32,
    pub(super) find: &'a dyn Fn(Vec3) -> Anchor,
}

#[derive(Clone, Copy)]
struct Stitch {
    at: Vec3,
    bare: f32,
    edge: f32,
    round: Option<f32>,
}

struct Thread<'a> {
    middle: Anchor,
    mark: BrowMark,
    stitches: Vec<Stitch>,
    on: &'a Forehead<'a>,
}

fn tilt(raise: f32, knit: f32) -> f32 {
    0.78 * knit.max(0.0) - 0.66 * (-knit).max(0.0) - 0.27 * raise.clamp(0.0, SET)
}

fn risen(raise: f32, knit: f32) -> f32 {
    let (scowl, worry) = (knit.max(0.0), (-knit).max(0.0));
    let own = RAISED * raise.clamp(0.0, SET) + LOWERED * raise.min(0.0);
    own + WORRIED * worry - SCOWLED * scowl
}

fn leaned(from: Vec3, to: Vec3, part: f32) -> Mat4 {
    let axis = from.cross(to);
    let turn = axis.length().atan2(from.dot(to));
    Mat4::from_axis_angle(axis.normalize_or(Vec3::X), turn * part)
}

impl<'a> Thread<'a> {
    fn new(brow: &[Anchor], mark: BrowMark, on: &'a Forehead<'a>) -> Option<Self> {
        let last = brow.len().saturating_sub(1);
        let stitch = |(i, anchor): (usize, &Anchor)| Stitch {
            at: anchor.at,
            bare: (BARE * mark.thick).min((on.hair)(anchor.at) - NO_WORSE * on.unit),
            edge: if i == 0 || i == last {
                on.ahead(anchor.at) - NO_WORSE
            } else {
                -1.0
            },
            round: [1.2, 0.8, 0.4, 0.0]
                .map(|share| share * mark.thick)
                .into_iter()
                .find(|round| on.backed(anchor.at, *round, 0.0)),
        };
        Some(Self {
            middle: *brow.get(brow.len() / 2)?,
            mark,
            stitches: brow.iter().enumerate().map(stitch).collect(),
            on,
        })
    }

    fn lies(&self, by: Mat4, off: f32, hold: Hold) -> bool {
        self.stitches.iter().all(|stitch| {
            let p = by.transform_point3(stitch.at);
            let near = ((self.on.face)(p) - off).abs() < hold.gap * self.on.unit;
            let bare = || (self.on.hair)(p) > stitch.bare;
            let backed = || {
                stitch
                    .round
                    .is_none_or(|round| self.on.backed(p, round, off))
            };
            let edge = stitch.edge.min(hold.edge);
            near && bare() && backed() && (edge <= -1.0 || self.on.ahead(p) > edge)
        })
    }

    fn held(&self, knit: f32, lean: f32, rise: f32) -> bool {
        let Anchor { at, out } = self.middle;
        let set = Mat4::from_translation(axes(self.middle)[1] * (rise * self.on.unit));
        [0.0, lean].into_iter().all(|raise| {
            let turn = Mat4::from_axis_angle(out, tilt(raise, knit));
            self.lies(set * about(at, turn), 0.0, LIFT)
        })
    }

    fn span(&self, knit: f32) -> Span {
        let mut parts = (0..EASED).flat_map(|i| {
            let knit = knit * (1.0 - float(i) / float(EASED));
            [(knit, SET), (knit, 0.0)]
        });
        let held = parts.find_map(|(knit, lean)| Some((knit, lean, self.rise(knit, lean)?)));
        let (knit, lean, rise) = held.unwrap_or_default();
        Span {
            knit,
            lean,
            low: self.low(knit, lean, rise),
            rise,
            top: self.top(knit, lean, rise),
        }
    }

    fn rise(&self, knit: f32, lean: f32) -> Option<f32> {
        let lies = |rise: f32| self.held(knit, lean, rise);
        let part = |i: usize| float(i) / float(RISES);
        let (from, most) = (-SCOWLED * knit.max(0.0), risen(SET, knit));
        let higher = |i: usize| mix(from, most, part(i));
        match (0..=RISES).find(|i| !lies(higher(*i))) {
            None => Some(most),
            Some(0) if knit == 0.0 => None,
            Some(0) => {
                let mut lower = (1..=RISES).map(|i| from - HIGHEST * part(i));
                lower.find(|rise| lies(*rise))
            }
            Some(first) => Some(higher(first.saturating_sub(2))),
        }
    }

    fn low(&self, knit: f32, lean: f32, rise: f32) -> f32 {
        let from = risen(0.0, knit).min(rise);
        let lower = (1..=RISES).map(|i| from - LOWERED * float(i) / float(RISES));
        let lies = |rise: &f32| self.held(knit, lean, *rise);
        lower.take_while(lies).last().unwrap_or(from)
    }

    fn top(&self, knit: f32, lean: f32, rise: f32) -> Top {
        let (middle, on) = (self.middle, self.on);
        let up = axes(middle)[1] * on.unit;
        let set = middle.at + up * rise;
        let off = PROUD * self.mark.thick + on.pile;
        let turn = Mat4::from_axis_angle(middle.out, tilt(lean, knit));
        let half = self.mark.length * 0.5;
        let on_front = |rise: f32| {
            let at = middle.at + up * rise;
            let top = (on.find)(at);
            let ends = [at - Vec3::X * half, at + Vec3::X * half].map(on.find);
            let near = top.at.distance(middle.at) < 2.0 * HIGHEST * on.unit;
            let ahead = ends.iter().all(|end| end.out.z > LIFT.edge);
            let onto = top.at + top.out * off - set;
            let by = Mat4::from_translation(set + onto - middle.at)
                * about(middle.at, leaned(middle.out, top.out, 1.0) * turn);
            let front = near && ahead && top.out.z > middle.out.z - TURNED;
            (front && self.lies(by, off, TOP)).then_some(Top { onto, out: top.out })
        };
        let most = (HIGHEST - SCOWLED * knit.max(0.0)).max(rise);
        let rises = (1..=8).map(|i| mix(rise, most, float(i) / 8.0));
        let still = Top {
            onto: Vec3::ZERO,
            out: middle.out,
        };
        rises.map_while(on_front).last().unwrap_or(still)
    }
}

impl Forehead<'_> {
    fn ahead(&self, p: Vec3) -> f32 {
        slope(p, 0.02 * self.unit, self.face).z
    }

    fn backed(&self, p: Vec3, round: f32, off: f32) -> bool {
        let deep = p - Vec3::Z * (BACKED * self.unit + off);
        let edges = [Vec3::Y, Vec3::X, Vec3::NEG_X].map(|way| deep + way * round);
        edges.into_iter().all(|edge| (self.face)(edge) < 0.0)
    }
}

impl Climb {
    pub(super) fn new(brow: &[Anchor], mark: Option<BrowMark>, on: &Forehead) -> Self {
        let thread = mark.and_then(|mark| Thread::new(brow, mark, on));
        let at = |thread: Thread| {
            std::array::from_fn(|i| thread.span(float(i) / float(TILTS - 1) * 2.0 - 1.0))
        };
        Self {
            at: thread.map_or_else(Default::default, at),
        }
    }

    fn at(&self, knit: f32) -> Span {
        let on = f32::midpoint(knit.clamp(-1.0, 1.0), 1.0) * float(TILTS - 1);
        let low = crate::count::whole(on, TILTS - 2);
        let part = on - float(low);
        let of = |i: usize| self.at.get(i).copied().unwrap_or_default();
        let (a, b) = (of(low), of(low + 1));
        Span {
            knit: mix(a.knit, b.knit, part),
            lean: mix(a.lean, b.lean, part),
            low: mix(a.low, b.low, part),
            rise: mix(a.rise, b.rise, part),
            top: Top {
                onto: a.top.onto.lerp(b.top.onto, part),
                out: a.top.out.lerp(b.top.out, part),
            },
        }
    }
}

impl Mask {
    pub(super) fn pose_brow(
        &self,
        face: &Face,
        right: bool,
        set: &mut impl FnMut(Part, bool, Mat4),
    ) {
        let side = if right { 1.0 } else { -1.0 };
        let middle = self.brow.get(self.brow.len() / 2);
        let middle = mirrored_anchor(middle.copied().unwrap_or(self.eye), right);
        let (raise, knit) = (face.raise.of(right), face.knit.of(right));
        let more = ((raise - SET) / (1.0 - SET)).max(0.0);
        let Span {
            knit,
            lean,
            low,
            rise,
            top,
        } = self.climb.at(knit);
        let climb = risen(raise, knit).min(rise).max(low);
        let turn = Mat4::from_axis_angle(middle.out, side * tilt(raise.min(lean), knit));
        let up = axes(middle)[1] * (climb * self.unit);
        let top = mirrored_anchor(
            Anchor {
                at: top.onto,
                out: top.out,
            },
            right,
        );
        let turn = leaned(middle.out, top.out, more) * turn;
        let lift = Mat4::from_translation(up + top.at * more);
        set(Part::Brow, right, lift * about(middle.at, turn));
    }
}
