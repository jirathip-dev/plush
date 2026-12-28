use loom_render::Vec3;

use super::bend::{DIALS, Dials, narrow};
use super::settle::{DONE, LOST, PROBE, Pulled, Settling, State, dot, plus};

const LEFT: f64 = 1e-6;
const NEAR: f64 = 0.002;
const REACH: f64 = 0.35;
const CLOSE: f64 = 5e-5;
const FEW: f32 = 1e-3;
const AROUND: f64 = 0.2;
const TRIES: usize = 14;
const BEST: usize = 8;
const LOW: [f64; 3] = [0.0, -0.3, -0.7];
const LEAN: [f64; 5] = [0.0, -0.3, 0.2, -0.7, 0.45];
const ROLL: [f64; 3] = [0.0, -0.6, 0.6];

type Places<'a> = &'a dyn Fn(&Dials) -> Vec<Vec3>;
type Slopes = [Vec<Vec3>; DIALS];

pub(super) struct Search<'a> {
    range: &'a [[f64; 2]; DIALS],
    falls: [bool; DIALS],
    used: [bool; DIALS],
    rigid: Places<'a>,
    hung: Places<'a>,
}

#[derive(Clone)]
struct Found {
    by: Dials,
    hung: Vec<Vec3>,
    cost: f64,
    gap: f32,
}

fn sum(one: Vec<Vec3>, other: &[Vec3]) -> Vec<Vec3> {
    one.into_iter().zip(other).map(|(a, b)| a + *b).collect()
}

impl<'a> Search<'a> {
    pub(super) fn new(
        range: &'a [[f64; 2]; DIALS],
        [rigid, hung]: [Places<'a>; 2],
        (start, pulled): (&Dials, &[Pulled]),
        [free, under]: [[bool; DIALS]; 2],
    ) -> Self {
        let moved = |at, free| {
            let settling = Settling {
                pulled,
                range,
                free,
                at,
            };
            settling.used(start)
        };
        let falls = moved(hung, under);
        let mut used = moved(rigid, free);
        for (used, falls) in used.iter_mut().zip(falls) {
            *used |= falls;
        }
        Self {
            range,
            falls,
            used,
            rigid,
            hung,
        }
    }

    pub(super) fn from(&self, start: &Dials, pulled: &[Pulled]) -> Dials {
        let mut best = self.walk(start, pulled);
        if best.gap < narrow(CLOSE) {
            return best.by;
        }
        let wide = self.spread(*start, false, pulled);
        let (first, others) = wide.split_at(BEST);
        self.better(&mut best, first, pulled);
        if (narrow(CLOSE)..FEW).contains(&best.gap) {
            let near = self.spread(best.by, true, pulled);
            self.better(&mut best, near.split_at(BEST).0, pulled);
            self.better(&mut best, others.split_at(BEST).0, pulled);
        }
        best.by
    }

    fn better(&self, best: &mut Found, all: &[Found], pulled: &[Pulled]) {
        for from in all {
            if best.gap < narrow(CLOSE) {
                break;
            }
            let own = self.walk(&from.by, pulled);
            if own.cost < best.cost {
                *best = own;
            }
        }
    }

    pub(super) fn eased(&self, start: &Dials, pulled: &[Pulled]) -> Dials {
        let places = sum((self.rigid)(start), &(self.hung)(start));
        let mut held = places.iter().zip(pulled).filter(|(_, own)| own.held());
        if held.all(|(at, own)| at.distance(own.to) < narrow(CLOSE)) {
            return *start;
        }
        self.walk(start, pulled).by
    }

    fn spread(&self, start: Dials, near: bool, pulled: &[Pulled]) -> Vec<Found> {
        let [low, lean, roll, ..] = *self.range;
        let part = move |own: f64, [least, most]: [f64; 2], by: f64| {
            if near {
                (own + by * AROUND).clamp(least, most)
            } else {
                by.abs() * if by < 0.0 { least } else { most }
            }
        };
        let all = LOW.into_iter().flat_map(|y| LEAN.map(|lean| [y, lean]));
        let all = all.flat_map(|[y, lean]| ROLL.map(|roll| [y, lean, roll]));
        let all = all.map(|by| {
            let mut own = start;
            for ((own, range), by) in own.iter_mut().zip([low, lean, roll]).zip(by) {
                *own = part(*own, range, by);
            }
            self.found(own, pulled)
        });
        let mut all: Vec<Found> = all.collect();
        all.sort_by(|a, b| a.cost.total_cmp(&b.cost));
        all
    }

    fn found(&self, by: Dials, pulled: &[Pulled]) -> Found {
        let hung = (self.hung)(&by);
        let places = sum((self.rigid)(&by), &hung);
        let gaps = places
            .iter()
            .zip(pulled)
            .map(|(at, own)| at.distance(own.to));
        let gap = gaps.fold(0.0, f32::max);
        let cost = State::new((by, &[0.0; DIALS]), places, pulled, LEFT).cost;
        Found {
            by,
            hung,
            cost,
            gap,
        }
    }

    fn walk(&self, start: &Dials, pulled: &[Pulled]) -> Found {
        let mut now = self.found(*start, pulled);
        let mut best = now.clone();
        let mut slopes = self.slopes(&now, NEAR);
        let (mut reach, mut lost) = (REACH, 0);
        for _ in 0..TRIES {
            if best.gap < narrow(DONE) || lost > LOST {
                break;
            }
            let next = self.next(&now, &slopes, reach, pulled);
            let way = plus(&next, &now.by, -1.0);
            if dot(&way, &way).sqrt() < DONE {
                break;
            }
            let next = self.found(next, pulled);
            lost = if next.cost < best.cost { 0 } else { lost + 1 };
            if lost == 0 {
                best = next.clone();
            } else if lost % 2 == 0 {
                reach *= 0.3;
                now = best.clone();
                let wide = match lost {
                    2 => -NEAR,
                    4 => PROBE,
                    _ => -PROBE,
                };
                slopes = self.slopes(&now, wide);
                continue;
            }
            if next.cost < now.cost * 0.25 {
                self.learn(&mut slopes, &way, [&now.hung, &next.hung]);
            } else {
                slopes = self.slopes(&next, NEAR);
            }
            now = next;
        }
        best
    }

    fn next(&self, now: &Found, slopes: &Slopes, reach: f64, pulled: &[Pulled]) -> Dials {
        let mut range = *self.range;
        let near = range.iter_mut().zip(now.by).zip(self.falls);
        for (([low, high], by), _) in near.filter(|(_, falls)| *falls) {
            (*low, *high) = (low.max(by - reach), high.min(by + reach));
        }
        let at = |by: &Dials| {
            let mut hung = now.hung.clone();
            for ((slopes, by), was) in slopes.iter().zip(by).zip(now.by) {
                for (hung, slope) in hung.iter_mut().zip(slopes) {
                    *hung += *slope * narrow(by - was);
                }
            }
            sum((self.rigid)(by), &hung)
        };
        let settling = Settling {
            pulled,
            range: &range,
            free: self.used,
            at,
        };
        settling.settled(now.by, &self.used, [LEFT, DONE])
    }

    fn slopes(&self, now: &Found, wide: f64) -> Slopes {
        let mut dials = self.falls.iter().enumerate();
        std::array::from_fn(|_| {
            let Some((dial, true)) = dials.next().map(|(dial, falls)| (dial, *falls)) else {
                return Vec::new();
            };
            let mut near = now.by;
            if let Some(own) = near.get_mut(dial) {
                *own += wide;
            }
            let ends = (self.hung)(&near).into_iter().zip(&now.hung);
            ends.map(|(near, now)| (near - *now) / narrow(wide))
                .collect()
        })
    }

    fn learn(&self, slopes: &mut Slopes, way: &Dials, [was, now]: [&[Vec3]; 2]) {
        let mut miss: Vec<Vec3> = now.iter().zip(was).map(|(now, was)| *now - *was).collect();
        let mut long = 0.0;
        for ((slopes, by), _) in slopes.iter().zip(way).zip(self.falls).filter(|own| own.1) {
            long += by * by;
            for (miss, slope) in miss.iter_mut().zip(slopes) {
                *miss -= *slope * narrow(*by);
            }
        }
        for (slopes, by) in slopes.iter_mut().zip(way).filter(|_| long > 0.0) {
            for (slope, miss) in slopes.iter_mut().zip(&miss) {
                *slope += *miss * narrow(by / long);
            }
        }
    }
}
