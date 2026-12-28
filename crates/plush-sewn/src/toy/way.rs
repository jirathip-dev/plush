use loom_render::Vec3;
use plushspec::PlushRigPose;

use super::again::MET;
use super::bend::{DIALS, Dials};
use super::poser::{Asked, How, Poser};
use super::settle::{dot, plus};

const STEPS: u8 = 16;
const UNEVEN: f64 = 3.0;
const SMALL: f64 = 0.05;

#[derive(Clone)]
pub(super) struct End<'a> {
    pub(super) held: Vec<Asked<'a>>,
    pub(super) by: Dials,
    pub(super) pose: PlushRigPose,
    ahead: Option<(Vec<usize>, Way)>,
}

impl End<'_> {
    fn whose(&self) -> Vec<usize> {
        self.held.iter().map(|own| own.index).collect()
    }
}

#[derive(Clone)]
pub(super) struct Way {
    all: Vec<Dials>,
    widest: f64,
}

pub(super) fn between(one: &Dials, other: &Dials, part: f32) -> Dials {
    plus(one, &plus(other, one, -1.0), f64::from(part))
}

fn far(one: &Dials, other: &Dials) -> f64 {
    let way = plus(one, other, -1.0);
    dot(&way, &way).sqrt()
}

impl Way {
    fn new(all: Vec<Dials>) -> Self {
        let gaps = all.iter().zip(all.iter().skip(1));
        let widest = gaps.map(|(one, next)| far(one, next)).fold(0.0, f64::max);
        Self { all, widest }
    }

    pub(super) fn leads(&self) -> bool {
        let ends = self.all.first().zip(self.all.last());
        let even = ends.map_or(0.0, |(one, last)| far(one, last)) / f64::from(STEPS);
        self.widest <= SMALL.max(even * UNEVEN)
    }

    pub(super) fn at(&self, part: f32) -> Dials {
        let gone = part * f32::from(STEPS);
        let steps = self.all.iter().zip(self.all.iter().skip(1)).zip(0..STEPS);
        let at = |((one, next), step): ((&Dials, &Dials), u8)| {
            let gone = gone - f32::from(step);
            (gone <= 1.0).then(|| between(one, next, gone))
        };
        let last = self.all.last().copied().unwrap_or([0.0; DIALS]);
        steps.map(at).find_map(|own| own).unwrap_or(last)
    }
}

fn whole<'a>(asked: impl Iterator<Item = &'a Asked<'a>>) -> Vec<Asked<'a>> {
    let own = asked.map(|own| Asked {
        amount: 1.0,
        ..*own
    });
    own.collect()
}

fn company<'a>(all: &'a [Asked<'a>], held: &[Asked]) -> Vec<Asked<'a>> {
    let mut span = [f32::NEG_INFINITY, f32::INFINITY];
    let shared = |[from, to]: [f32; 2], own: &Asked| {
        let [start, end] = own.span;
        [from.max(start), to.min(end)]
    };
    for own in held {
        span = shared(span, own);
    }
    let mut with = Vec::new();
    for own in all {
        let both = shared(span, own);
        let [from, to] = both;
        if held.iter().any(|held| held.index == own.index) {
            with.push(own);
        } else if from < to {
            span = both;
            with.push(own);
        }
    }
    whole(with.into_iter())
}

impl Poser<'_> {
    fn alone<'a>(&self, base: &PlushRigPose, held: Vec<Asked<'a>>, by: Option<&Dials>) -> End<'a> {
        let (by, pose) = self.whole(base, &held, by);
        End {
            held,
            by,
            pose,
            ahead: None,
        }
    }

    pub(super) fn ends<'a>(
        &self,
        base: &PlushRigPose,
        all: &'a [Asked<'a>],
        levels: &[f32],
    ) -> Vec<End<'a>> {
        let mut alone: Vec<End> = Vec::new();
        let mut ends = Vec::new();
        for least in levels.iter().rev() {
            let held = whole(all.iter().filter(|own| own.amount >= *least));
            let with = company(all, &held);
            let mut known = |held: Vec<Asked<'a>>| {
                let wanted: Vec<usize> = held.iter().map(|own| own.index).collect();
                let same = |end: &&End| end.whose() == wanted;
                if let Some(end) = alone.iter().find(same) {
                    return end.clone();
                }
                let end = self.alone(base, held, None);
                alone.push(end.clone());
                end
            };
            let own = known(held);
            ends.push(if with.len() == own.held.len() {
                own
            } else {
                self.led(base, own, &known(with))
            });
        }
        ends.reverse();
        ends
    }

    fn led<'a>(&self, base: &PlushRigPose, own: End<'a>, all: &End) -> End<'a> {
        let way = self.new_way(base, [&own, all]);
        let mut found = (own, way);
        if !found.1.leads() {
            let other = self.alone(base, found.0.held.clone(), Some(&all.by));
            let off = |end: &End| {
                let at = self.at(&end.held, &end.pose).into_iter().zip(&end.held);
                at.map(|(at, own)| at.distance(own.to)).fold(0.0, f32::max)
            };
            if off(&other) < MET.max(off(&found.0)) {
                let way = self.new_way(base, [&other, all]);
                if way.widest < found.1.widest {
                    found = (other, way);
                }
            }
        }
        let (own, way) = found;
        End {
            ahead: Some((all.whose(), way)),
            ..own
        }
    }

    pub(super) fn way(&self, base: &PlushRigPose, [from, to]: [&End; 2]) -> Way {
        match &from.ahead {
            Some((whose, way)) if *whose == to.whose() && to.ahead.is_none() => way.clone(),
            _ => self.new_way(base, [from, to]),
        }
    }

    fn new_way(&self, base: &PlushRigPose, [from, to]: [&End; 2]) -> Way {
        let there = self.walk(base, [from, to], false);
        if there.leads() {
            return there;
        }
        let back = self.walk(base, [from, to], true);
        if back.widest < there.widest {
            back
        } else {
            there
        }
    }

    fn walk(&self, base: &PlushRigPose, [from, to]: [&End; 2], back: bool) -> Way {
        let goals = [from, to].map(|end| self.at(&from.held, &end.pose));
        let [goals, others] = goals;
        let [first, last] = if back {
            [&to.by, &from.by]
        } else {
            [&from.by, &to.by]
        };
        let mut was = *first;
        let mut all = vec![was];
        for step in 1..STEPS {
            let part = f32::from(step) / f32::from(STEPS);
            let part = if back { 1.0 - part } else { part };
            let eases = to.held.iter().map(|own| Asked {
                amount: part,
                ..*own
            });
            let both: Vec<Asked> = eases.chain(from.held.iter().copied()).collect();
            let at = goals.iter().zip(&others);
            let at: Vec<Vec3> = at.map(|(a, b)| a.lerp(*b, part)).collect();
            let next = between(&was, last, 1.0 / f32::from(STEPS - step + 1));
            was = self.near(
                &self.bend(base, &both),
                &from.held,
                (&next, &at),
                How::Along,
            );
            all.push(was);
        }
        all.push(*last);
        if back {
            all.reverse();
        }
        Way::new(all)
    }
}
