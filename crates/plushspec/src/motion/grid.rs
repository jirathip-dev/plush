use super::SoftPlace;
use std::collections::BTreeMap;

/// How far everything in and around a soft thing has moved in one frame (BODY.md §3).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SoftField {
    grain: f32,
    places: BTreeMap<[i32; 3], [f32; 3]>,
    ends: [[i32; 2]; 3],
}

#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    reason = "a float to int cast saturates, and what saturates is no i32"
)]
fn whole(step: f64) -> i64 {
    step as i64
}

#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    reason = "the nearest f32 is wanted"
)]
fn narrow(x: f64) -> f32 {
    x as f32
}

impl SoftPlace {
    /// Where the place `on` of a grid lies, whose places are `grain` metres apart.
    #[must_use]
    pub fn rest(on: [i32; 3], grain: f32) -> [f32; 3] {
        on.map(|on| narrow(f64::from(on) * f64::from(grain)))
    }

    /// The two steps of such a grid on both sides of `x`, along one axis, each with its share of what `x` does. `None` for a step so far out that no `on` can tell it.
    #[must_use]
    pub fn beside(x: f32, grain: f32) -> [Option<(i32, f64)>; 2] {
        let (x, grain) = (f64::from(x), f64::from(grain));
        let past = |step: f64| step.mul_add(-grain, x) / grain;
        let near = (x / grain).floor();
        let low = if past(near) < 0.0 { near - 1.0 } else { near };
        let high = low + 1.0;
        [(low, -past(high)), (high, past(low))].map(|(step, share)| {
            let step = i32::try_from(whole(step)).ok();
            step.filter(|_| low.is_finite()).map(|step| (step, share))
        })
    }
}

impl SoftField {
    /// The field of `moved` places, `grain` metres apart. One without a sound `grain` moves nothing.
    #[must_use]
    pub fn new(grain: f32, moved: &[SoftPlace]) -> Self {
        let sound = grain.is_finite() && grain > 0.0;
        let own = moved
            .iter()
            .filter(|own| sound && own.by.iter().any(|by| *by != 0.0));
        let mut ends = [[i32::MAX, i32::MIN]; 3];
        let places = own.map(|own| {
            for ([low, high], on) in ends.iter_mut().zip(own.on) {
                (*low, *high) = ((*low).min(on), (*high).max(on));
            }
            (own.on, own.by)
        });
        Self {
            grain,
            places: places.collect(),
            ends,
        }
    }

    #[must_use]
    pub fn is_still(&self) -> bool {
        self.places.is_empty()
    }

    fn around(&self, p: [f32; 3]) -> impl Iterator<Item = (f64, [f32; 3])> {
        let ([x, y, z], [wide, high, deep]) = (p, self.ends);
        let [x, y, z] = [(x, wide), (y, high), (z, deep)].map(|(x, [low, high])| {
            let beside = SoftPlace::beside(x, self.grain).into_iter().flatten();
            beside.filter(move |(on, _)| (low..=high).contains(on))
        });
        z.flat_map(move |(k, c)| {
            let x = x.clone();
            y.clone().flat_map(move |(j, b)| {
                let own = move |(i, a)| Some((a * b * c, *self.places.get(&[i, j, k])?));
                x.clone().filter_map(own)
            })
        })
    }

    /// Whether a place around `p` has moved, so that `p` may have.
    #[must_use]
    pub fn reaches(&self, p: [f32; 3]) -> bool {
        self.around(p).next().is_some()
    }

    /// How far `p`, a place of the thing at rest, has moved: evenly mixed from the eight places of the grid around it. A place that is not told has not moved.
    #[must_use]
    pub fn at(&self, p: [f32; 3]) -> [f32; 3] {
        let mut sum = [0.0; 3];
        for (share, by) in self.around(p) {
            for (sum, by) in sum.iter_mut().zip(by) {
                *sum += f64::from(by) * share;
            }
        }
        sum.map(narrow)
    }
}
