use loom_render::Vec3;

use super::bend::{DIALS, Dials};

pub(super) const ROUNDS: usize = 60;
pub(super) const PROBE: f64 = 0.01;
pub(super) const DONE: f64 = 2e-5;
pub(super) const LOST: usize = 6;
const LEFT: [[f64; 2]; 4] = [[1.0, 0.02], [1e-2, 0.02], [1e-4, 0.01], [1e-6, DONE]];
pub(super) const FIRM: [f64; 2] = [1e-8, 1e-6];
pub(super) const ALONG: [f64; 2] = [1e-6, DONE];
const HELD: f64 = 0.3;
const NOISE: f64 = 3e-7;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pulled {
    pub(super) to: Vec3,
    loose: f64,
    pub(super) size: f64,
}

impl Pulled {
    pub(super) fn new(to: Vec3, amount: f32, size: f32) -> Self {
        Self {
            to,
            loose: 1.0 - f64::from(amount),
            size: f64::from(size),
        }
    }

    pub(super) fn held(&self) -> bool {
        self.loose <= 0.0
    }

    fn firm(&self, left: f64) -> f64 {
        ((1.0 - self.loose) / (self.loose + left)).sqrt() / self.size
    }
}

type Slopes = [Vec<f64>; DIALS];

pub(super) struct State {
    by: Dials,
    off: Vec<f64>,
    pub(super) cost: f64,
    short: f64,
}

impl State {
    pub(super) fn new(
        (by, middle): (Dials, &Dials),
        places: Vec<Vec3>,
        pulled: &[Pulled],
        left: f64,
    ) -> Self {
        let mut off = Vec::new();
        let mut short = 0.0;
        for (at, own) in places.into_iter().zip(pulled) {
            let (own, firm) = ((at - own.to).as_dvec3(), own.firm(left));
            off.extend((own * firm).to_array());
            short += own.length() * firm * firm;
        }
        let bent = plus(&by, middle, -1.0);
        let cost = dot(&bent, &bent) + dot(&off, &off);
        Self {
            by,
            off,
            cost,
            short,
        }
    }
}

pub(super) struct Settling<'a, At> {
    pub(super) pulled: &'a [Pulled],
    pub(super) range: &'a [[f64; 2]; DIALS],
    pub(super) free: [bool; DIALS],
    pub(super) at: At,
}

pub(super) fn dot(one: &[f64], other: &[f64]) -> f64 {
    one.iter().zip(other).map(|(a, b)| a * b).sum()
}

pub(super) fn plus(one: &Dials, other: &Dials, by: f64) -> Dials {
    let mut sum = *one;
    for (own, other) in sum.iter_mut().zip(other) {
        *own += other * by;
    }
    sum
}

impl<At: Fn(&Dials) -> Vec<Vec3>> Settling<'_, At> {
    pub(super) fn used(&self, by: &Dials) -> [bool; DIALS] {
        let slopes = self.slopes(by, &self.free, 1.0);
        slopes.map(|row| row.iter().any(|by| *by != 0.0))
    }

    pub(super) fn begun(&self, start: &Dials) -> (Dials, [bool; DIALS]) {
        let used = self.used(start);
        let mut by = *start;
        for (own, used) in by.iter_mut().zip(used) {
            *own = if used { *own } else { 0.0 };
        }
        (by, used)
    }

    pub(super) fn from(&self, start: &Dials) -> Dials {
        let (mut by, used) = self.begun(start);
        for [left, done] in LEFT {
            by = self.settled(by, &used, [left, done]);
        }
        by
    }

    pub(super) fn beside(&self, start: &Dials, firm: [f64; 2]) -> Dials {
        let (by, used) = self.begun(start);
        self.settled(by, &used, firm)
    }

    pub(super) fn settled(&self, by: Dials, used: &[bool; DIALS], firm: [f64; 2]) -> Dials {
        self.about((&[0.0; DIALS], by), used, firm, ROUNDS)
    }

    pub(super) fn about(
        &self,
        (middle, by): (&Dials, Dials),
        used: &[bool; DIALS],
        [left, done]: [f64; 2],
        rounds: usize,
    ) -> Dials {
        let state = |by: Dials| State::new((by, middle), (self.at)(&by), self.pulled, left);
        let mut now = state(by);
        let mut slopes = self.slopes(&now.by, used, left);
        let (mut held, mut lost) = (HELD, 0);
        for _ in 0..rounds {
            let stiff = held * now.short;
            let next = state(self.step((&now, middle), &slopes, used, 1.0 + stiff));
            let moved = plus(&next.by, &now.by, -1.0);
            let far = moved.iter().fold(0.0_f64, |far, by| far.max(by.abs()));
            let better = next.cost < now.cost;
            lost = if better { 0 } else { lost + 1 };
            if better || next.cost < now.cost + NOISE * now.short {
                now = next;
                held *= 0.2;
                slopes = self.slopes(&now.by, used, left);
            } else {
                held = (held * 5.0).max(1e-3);
            }
            if far < done && stiff < 1.0 || lost > LOST {
                break;
            }
        }
        now.by
    }

    pub(super) fn cost(&self, by: &Dials, middle: &Dials, left: f64) -> f64 {
        State::new((*by, middle), (self.at)(by), self.pulled, left).cost
    }

    fn slopes(&self, by: &Dials, used: &[bool; DIALS], left: f64) -> Slopes {
        let mut used = used.iter().enumerate();
        std::array::from_fn(|_| {
            let Some((dial, true)) = used.next().map(|(dial, used)| (dial, *used)) else {
                return Vec::new();
            };
            let probe = |way: f64| {
                let mut by = *by;
                if let Some(own) = by.get_mut(dial) {
                    *own += way;
                }
                (self.at)(&by)
            };
            let ends = probe(PROBE).into_iter().zip(probe(-PROBE));
            let slope = |((more, less), own): ((Vec3, Vec3), &Pulled)| {
                ((more - less).as_dvec3() * (own.firm(left) / (2.0 * PROBE))).to_array()
            };
            ends.zip(self.pulled).flat_map(slope).collect()
        })
    }

    fn step(
        &self,
        (now, middle): (&State, &Dials),
        slopes: &Slopes,
        used: &[bool; DIALS],
        stiff: f64,
    ) -> Dials {
        let mut pull = slopes.each_ref().map(|row| -dot(row, &now.off));
        pull = plus(&pull, &plus(&now.by, middle, -1.0), -1.0);
        let mut free = *used;
        let ends = now.by.iter().zip(self.range).zip(&pull);
        for (free, ((by, [low, high]), pull)) in free.iter_mut().zip(ends) {
            *free &= !(by <= low && *pull <= 0.0 || by >= high && *pull >= 0.0);
        }
        let step = solved(slopes, &pull, &free, stiff);
        let mut next = plus(&now.by, &step, 1.0);
        for (own, [low, high]) in next.iter_mut().zip(self.range) {
            *own = own.clamp(*low, *high);
        }
        next
    }
}

fn solved(slopes: &Slopes, pull: &Dials, free: &[bool; DIALS], stiff: f64) -> Dials {
    let kept = |mut of: Dials| {
        for (own, free) in of.iter_mut().zip(free) {
            *own = if *free { *own } else { 0.0 };
        }
        of
    };
    let rows = slopes.iter().map(Vec::len).max().unwrap_or_default();
    let push = |way: &Dials| {
        let mut sum = vec![0.0; rows];
        for (row, by) in slopes.iter().zip(way) {
            for (sum, slope) in sum.iter_mut().zip(row) {
                *sum += slope * by;
            }
        }
        plus(&slopes.each_ref().map(|row| dot(row, &sum)), way, stiff)
    };
    let mut step = [0.0; DIALS];
    let mut left = kept(*pull);
    let mut way = left;
    let mut size = dot(&left, &left);
    let least = size * 1e-24;
    for _ in 0..rows * 2 + 8 {
        if size <= least {
            break;
        }
        let pushed = kept(push(&way));
        let by = size / dot(&way, &pushed);
        step = plus(&step, &way, by);
        left = plus(&left, &pushed, -by);
        let next = dot(&left, &left);
        way = plus(&left, &way, next / size);
        size = next;
    }
    step
}
