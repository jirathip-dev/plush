use std::f32::consts::TAU;

use plushspec::PlushRigPose;

use crate::face;
use crate::ground::{Posture, Room};
use crate::leg::{Climb, Detour};
use crate::reaction_keys::{DEFEAT, DODGE, DOWN, GET_UP, KNOCKDOWN, Key, Pace, STAGGER};
use crate::talk::part;
use crate::{BodyShape, Cue, Foot, Mark};

/// Whole-body motion over a host's pose that keeps the feet and hips on the ground and leaves the face alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reaction {
    Dodge,
    Stagger,
    Knockdown,
    Downed,
    GetUp,
    Defeat,
}

const DODGE_MARKS: [Mark; 0] = [];
const STAGGER_MARKS: [Mark; 3] = [
    Mark::new(Cue::Impact, 0.20),
    Mark::new(Cue::Footfall(Foot::Right), 0.42),
    Mark::new(Cue::Footfall(Foot::Right), 1.0),
];
const KNOCKDOWN_MARKS: [Mark; 2] = [Mark::new(Cue::Impact, 0.20), Mark::new(Cue::Impact, 0.56)];
const GET_UP_MARKS: [Mark; 2] = [
    Mark::new(Cue::Footfall(Foot::Left), 0.70),
    Mark::new(Cue::Footfall(Foot::Right), 0.70),
];
const DEFEAT_MARKS: [Mark; 1] = [Mark::new(Cue::Impact, 0.60)];

const MOMENTS: f32 = 150.0;
const NEAR: f32 = 10.0;
const CLIMB: f32 = 5.0;

impl Reaction {
    pub const ALL: [Self; 6] = [
        Self::Dodge,
        Self::Stagger,
        Self::Knockdown,
        Self::Downed,
        Self::GetUp,
        Self::Defeat,
    ];

    /// Moments for sound and effects, in order of time.
    #[must_use]
    pub const fn marks(self) -> &'static [Mark] {
        match self {
            Self::Dodge | Self::Downed => &DODGE_MARKS,
            Self::Stagger => &STAGGER_MARKS,
            Self::Knockdown => &KNOCKDOWN_MARKS,
            Self::GetUp => &GET_UP_MARKS,
            Self::Defeat => &DEFEAT_MARKS,
        }
    }

    /// Whether the motion ends in a pose to hold and not in the caller's pose.
    #[must_use]
    pub const fn holds(self) -> bool {
        matches!(self, Self::Knockdown | Self::Downed | Self::Defeat)
    }

    /// Samples the motion on `base`, clamping progress to [0, 1]; a base that already lies returns unchanged.
    #[must_use]
    pub fn sample(self, shape: &BodyShape, base: &PlushRigPose, progress: f32) -> PlushRigPose {
        let t = face::part(progress);
        if base.lie.0 || (self.leaves_base() && t <= 0.0) || (self.returns() && t >= 1.0) {
            return base.clone();
        }
        Motion::sample(self, shape, base, t)
    }

    const fn leaves_base(self) -> bool {
        !matches!(self, Self::Downed | Self::GetUp)
    }

    const fn returns(self) -> bool {
        matches!(self, Self::Dodge | Self::Stagger | Self::GetUp)
    }

    fn held(self, mut own: Posture, t: f32) -> Posture {
        if matches!(self, Self::Downed) {
            let breath = 0.5 - 0.5 * (t * TAU).cos();
            own.pose.head[0] -= 3.0 * breath;
            part(&mut own.pose, 2.0 * breath);
        }
        own
    }

    const fn keys(self) -> &'static [Key] {
        match self {
            Self::Dodge => &DODGE,
            Self::Stagger => &STAGGER,
            Self::Knockdown => &KNOCKDOWN,
            Self::Downed => &[],
            Self::GetUp => &GET_UP,
            Self::Defeat => &DEFEAT,
        }
    }
}

struct Stop {
    at: f32,
    pace: Pace,
    lift: f32,
    own: Posture,
    low: Posture,
}

struct Span {
    from: Stop,
    to: Stop,
    stands: [bool; 2],
    detours: [Detour; 2],
}

struct Motion<'a> {
    shape: &'a BodyShape,
    room: Room,
    stand: Posture,
    spans: Vec<Span>,
}

impl<'a> Motion<'a> {
    fn sample(
        reaction: Reaction,
        shape: &'a BodyShape,
        base: &PlushRigPose,
        t: f32,
    ) -> PlushRigPose {
        let mut motion = Self {
            shape,
            room: Room::of(shape, base),
            stand: Posture::standing(shape, base),
            spans: Vec::new(),
        };
        let own = (t * MOMENTS).floor();
        let around = [own - NEAR, own + 1.0 + NEAR].map(|moment| moment / MOMENTS);
        let first = (0.0, (!reaction.leaves_base()).then_some(&DOWN));
        let keys = reaction.keys().iter().map(|key| (key.at, Some(key)));
        let last = reaction.returns().then_some((1.0, None));
        let keys: Vec<_> = std::iter::once(first).chain(keys).chain(last).collect();
        for (from, to) in keys.iter().zip(keys.iter().skip(1)) {
            if from.0 <= around[1] && to.0 >= around[0] {
                let span = motion.span(motion.stop(*from), motion.stop(*to));
                motion.spans.push(span);
            }
        }
        let known = motion.span_at(t);
        let known = known.map(|span| (motion.at(span, t), span.stands));
        let (mut now, stands) = known.unwrap_or_else(|| {
            let held = motion.stop(*keys.last().unwrap_or(&first));
            let own = reaction.held(held.own, t);
            (own.at_rest(shape, motion.room, held.lift), [false; 2])
        });
        now.pose.y += motion.climb(t);
        now.above(shape, motion.room, stands)
    }

    fn stop(&self, (at, key): (f32, Option<&Key>)) -> Stop {
        let (shape, room) = (self.shape, self.room);
        let (pace, own, lift) = match key {
            None => (Pace::Even, self.stand.clone(), 0.0),
            Some(key) => {
                let own = key.posture(shape, &self.stand);
                let rises = matches!(key.pace, Pace::Rises);
                let lift = own.lift(shape, room, own.stands(&self.stand), rises);
                (key.pace, own, lift)
            }
        };
        let low = own.clone().at_rest(shape, room, lift);
        Stop {
            at,
            pace,
            lift,
            own,
            low,
        }
    }

    fn span(&self, from: Stop, to: Stop) -> Span {
        let ([al, ar], [bl, br]) = (from.own.stands(&self.stand), to.own.stands(&self.stand));
        Span {
            stands: [al && bl, ar && br],
            detours: Posture::detours(self.shape, [&from.low, &to.low], |t| to.pace.shares(t)),
            from,
            to,
        }
    }

    fn span_at(&self, t: f32) -> Option<&Span> {
        let mut spans = self.spans.iter();
        spans.find(|span| (span.from.at..span.to.at).contains(&t))
    }

    fn at(&self, span: &Span, t: f32) -> Posture {
        let Span {
            from, to, detours, ..
        } = span;
        let [body, feet] = to.pace.shares((t - from.at) / (to.at - from.at));
        let mid = from
            .own
            .toward(&to.own, [body, feet], self.shape.leg_length());
        let lift = from.lift + (to.lift - from.lift) * body;
        let mut mid = mid.at_rest(self.shape, self.room, lift);
        for (ankle, detour) in mid.ankles.iter_mut().zip(detours) {
            ankle.at += detour.at(feet);
        }
        mid
    }

    fn climb(&self, t: f32) -> f32 {
        let most = CLIMB * self.shape.leg_length() / MOMENTS;
        let climb = |moment: f32| {
            let t = moment / MOMENTS;
            let steps = self.span_at(t).filter(|span| span.stands != [true; 2]);
            steps.map_or_else(Climb::default, |span| {
                let own = self.at(span, t);
                own.climb(self.shape, self.room, span.stands)
            })
        };
        let own = t * MOMENTS;
        let first = own.floor() - NEAR;
        let around = std::iter::successors(Some(first), |moment| Some(moment + 1.0));
        let around = around.take_while(|moment| *moment <= first + 2.0 * NEAR + 2.0);
        let climbs: Vec<_> = around.map(|moment| (moment, climb(moment))).collect();
        let pairs = climbs.iter().zip(climbs.iter().skip(1));
        let needs = pairs.map(|((moment, now), (_, next))| {
            let ends = moment.min(MOMENTS - moment) - 1.0;
            (*moment, now.until(*next).min(ends.clamp(0.0, NEAR) * most))
        });
        let needs: Vec<_> = needs.collect();
        curve(&needs, most, own)
    }
}

fn curve(needs: &[(f32, f32)], most: f32, own: f32) -> f32 {
    let height = |own: f32| {
        let heights = needs
            .iter()
            .map(|(moment, need)| need - ((moment - own).abs() - 1.0).max(0.0) * most);
        heights.fold(0.0, f32::max)
    };
    height(own.floor()) * (1.0 - own.fract()) + height(own.floor() + 1.0) * own.fract()
}

#[cfg(test)]
mod tests {
    #[cfg(not(target_family = "wasm"))]
    mod property_reaction;
}
