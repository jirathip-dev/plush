use loom_render::Vec3;

use super::bend::{DIALS, Dials, narrow};
use super::settle::{ROUNDS, Settling};

pub(super) const MET: f32 = 5e-5;
const NEAR: f64 = 0.1;
const TAIL: usize = 20;
const WAY: [f64; 6] = [1.0, 0.1, 1e-2, 1e-3, 1e-4, 1e-5];
const CLOSE: [f64; 2] = [1e-6, 1e-5];
const CLOSER: usize = 16;
const FEW: usize = 12;
const THERE: f32 = 5e-7;
const STUCK: f32 = 0.995;
const NEAREST: f64 = 1e-8;
const SIDES: [f64; 3] = [0.0, -0.5, 0.5];
const TURNS: [[f64; 2]; 5] = [[0.0, 0.0], [-0.5, 0.0], [0.5, 0.0], [0.0, -0.5], [0.0, 0.5]];

impl<At: Fn(&Dials) -> Vec<Vec3>> Settling<'_, At> {
    pub(super) fn met(&self, start: &Dials) -> Dials {
        let (mut by, used) = self.begun(start);
        let mut middle = [0.0; DIALS];
        for left in WAY {
            by = self.about((&middle, by), &used, [left, CLOSE[1]], ROUNDS);
            middle = by;
        }
        let by = self.closer(&by);
        self.again(&by).unwrap_or(by)
    }

    pub(super) fn closer(&self, start: &Dials) -> Dials {
        let (mut by, used) = self.begun(start);
        let (near, mut last) = (self.near(), f32::INFINITY);
        for _ in 0..CLOSER {
            let gap = self.gap(&by);
            if gap < THERE || gap > near.max(last * STUCK) {
                break;
            }
            last = gap;
            by = self.about((&by, by), &used, CLOSE, FEW);
        }
        by
    }

    fn gap(&self, by: &Dials) -> f32 {
        let gaps = (self.at)(by).into_iter().zip(self.pulled);
        gaps.map(|(at, own)| at.distance(own.to))
            .fold(0.0, f32::max)
    }

    fn near(&self) -> f32 {
        let near = self.pulled.iter().map(|own| own.size * NEAR);
        narrow(near.fold(f64::INFINITY, f64::min))
    }

    fn again(&self, stuck: &Dials) -> Option<Dials> {
        let gap = self.gap(stuck);
        if gap < MET || gap > self.near() {
            return None;
        }
        let used = self.used(stuck);
        let ends = self.others(&used).into_iter().map(|from| {
            let by = self.about((stuck, from), &used, CLOSE, FEW);
            (self.cost(&by, stuck, NEAREST), by)
        });
        let (_, best) = ends.min_by(|one, other| one.0.total_cmp(&other.0))?;
        let best = self.closer(&best);
        (self.gap(&best) < MET).then_some(best)
    }

    fn others(&self, used: &[bool; DIALS]) -> Vec<Dials> {
        let part = |[low, high]: [f64; 2], by: f64| by.abs() * if by < 0.0 { low } else { high };
        let all = SIDES
            .into_iter()
            .flat_map(|lean| SIDES.map(|roll| [lean, roll]));
        let all = all.flat_map(|[lean, roll]| TURNS.map(|[turn, tail]| [lean, roll, turn, tail]));
        let mut others: Vec<Dials> = Vec::new();
        for [lean, roll, turn, tail] in all {
            let mut from = [0.0; DIALS];
            let own = from.iter_mut().zip(self.range).zip(used).enumerate();
            for (dial, ((own, range), _)) in own.filter(|(_, (_, used))| **used) {
                *own = match dial {
                    1 => part(*range, lean),
                    2 => part(*range, roll),
                    4 => part(*range, turn),
                    TAIL => part(*range, tail),
                    _ => 0.0,
                };
            }
            if !others.contains(&from) {
                others.push(from);
            }
        }
        others
    }
}
