use plushspec::PlushRigPose;

use super::gait::{Tread, mean_turns};
use super::walk::Stride;
use super::{airborne, swimming};
use crate::count::{finite, turned};

const RUNS: f32 = 1.7;
const WARMS_UP: f32 = 0.9;
const RISES: f32 = 4.5;
const PADDLES: f32 = 0.9;
const SWIMS: f32 = 1.6;
const STANDS: f32 = 0.05;
const STRIDES: f32 = 12.0;
const SETTLED: f32 = 0.005;

/// How a toy gets about right now, in metres and seconds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Moves {
    pub time: f32,
    /// How far its feet have gone, in lengths of its own body: metres over its size. It falls as the toy walks backward.
    pub gone: f32,
    pub pace: f32,
    /// Off the ground: how fast it rises.
    pub air: Option<f32>,
    pub swims: bool,
}

/// How much of each way to get about shows now, so one runs into the next.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Going {
    walk: f32,
    run: f32,
    runs: f32,
    air: f32,
    climb: f32,
    swim: f32,
    paddle: f32,
    gone: Option<f32>,
    phase: f32,
    up: [bool; 2],
    lands: bool,
}

fn share(part: f32, whole: f32) -> f32 {
    if whole > 0.0 {
        (part / whole).clamp(-1.0, 1.0)
    } else {
        0.0
    }
}

/// `from` on its way to `to`, after `dt` seconds of closing in at `rate` a second.
#[must_use]
pub fn closer(from: f32, to: f32, rate: f32, dt: f32) -> f32 {
    from + (to - from) * (1.0 - (-rate * finite(dt, 0.0).max(0.0)).exp())
}

impl Going {
    /// Goes on by `dt` seconds towards how it moves now.
    pub fn step(&mut self, stride: &Stride, moves: &Moves, dt: f32) {
        let on = |yes: bool| if yes { 1.0 } else { 0.0 };
        let was = *self;
        let grounded = moves.air.is_none() && !moves.swims;
        let (ground, swims) = (on(grounded), on(moves.swims));
        let run = ((moves.pace - RUNS) / WARMS_UP).clamp(0.0, 1.0) * ground;
        let walk = (moves.pace / 0.5).clamp(0.0, 1.0) * ground * (1.0 - run);
        self.walk = closer(self.walk, walk, STRIDES, dt);
        self.run = closer(self.run, run, STRIDES, dt);
        let aim = walk + run;
        let runs = if aim > 0.0 { run / aim } else { self.runs };
        if aim > 0.0 {
            self.runs = share(self.run, self.strides()).max(0.0);
        }
        let climb = moves.air.map_or(0.0, |by| (by / RISES).clamp(-1.0, 1.0));
        self.air = closer(self.air, on(moves.air.is_some()), 16.0, dt);
        self.climb = closer(self.climb, climb, 16.0, dt);
        let paddle = (moves.pace / SWIMS).clamp(0.0, 1.0) * swims;
        self.swim = closer(self.swim, swims, 8.0, dt);
        self.paddle = closer(self.paddle, paddle, 8.0, dt);
        let from = was.gone.unwrap_or(0.0);
        let gone = finite(moves.gone, from);
        self.gone = Some(gone);
        let fade = mean_turns([[was.strides(), was.runs], [aim, runs]], STRIDES * dt);
        let by = (gone - from) / (2.0 * stride.step) * fade;
        let hung = was.hangs();
        let falls = self.treads(by, hung || was.strides() < STANDS);
        let meets = hung && (self.strides() < STANDS || self.up.contains(&false));
        let down = grounded && !self.hangs() && was.gone.is_some();
        self.lands = down && (falls || meets);
    }

    fn hangs(&self) -> bool {
        self.air + self.swim > SETTLED
    }

    fn tread(&self) -> Tread {
        Tread {
            phase: self.phase,
            runs: self.runs,
        }
    }

    fn treads(&mut self, by: f32, anew: bool) -> bool {
        let before = self.tread();
        let mark = before.lands();
        if anew {
            self.up = before.feet().map(|foot| foot < mark);
        }
        self.phase = turned(self.phase + finite(by, 0.0));
        let mut lands = false;
        let feet = before.feet().into_iter().zip(self.tread().feet());
        for (up, (from, to)) in self.up.iter_mut().zip(feet) {
            let was = *up;
            if by > 0.0 {
                let lifts = to < from;
                *up = (was || lifts) && to < mark;
                lands |= (was && lifts) || ((was || lifts) && !*up);
            } else if by < 0.0 {
                let falls = to > from;
                *up = (was && !falls) || to < mark;
                lands |= falls;
            }
        }
        lands
    }

    /// How much it walks or runs, 0 to 1.
    #[must_use]
    pub fn strides(&self) -> f32 {
        self.walk + self.run
    }

    /// Whether a foot came down in the last step, at any pace between a walk and a run. In the air and in water none does; after them the first comes down once the legs have let go of the jump or the swim.
    #[must_use]
    pub const fn lands(&self) -> bool {
        self.lands
    }

    /// `base` as it gets about.
    #[must_use]
    pub fn pose(&self, stride: &Stride, base: &PlushRigPose, moves: &Moves) -> PlushRigPose {
        let shape = &stride.shape;
        let pose = stride.tread(base, self.tread(), self.strides());
        let pose = airborne(shape, &pose, share(self.climb, self.air), self.air);
        let paddle = share(self.paddle, self.swim);
        swimming(shape, &pose, [moves.time * PADDLES, paddle], self.swim)
    }
}

impl Stride {
    /// Whether a foot comes down between two distances of a whole walk or a whole run; [`Going::lands`] knows it for the paces between. Going back, a foot comes down where it lifts on the way ahead. A step from one to the next must be shorter than a stride.
    #[must_use]
    pub fn lands(&self, [from, to]: [f32; 2], runs: bool) -> bool {
        let tread = |gone: f32| Tread {
            phase: if runs {
                self.run_fraction(gone)
            } else {
                self.fraction(gone)
            },
            runs: if runs { 1.0 } else { 0.0 },
        };
        let (was, now) = (tread(from), tread(to));
        let past = |foot: f32| (foot - was.lands()).rem_euclid(1.0);
        let mut feet = was.feet().into_iter().zip(now.feet());
        feet.any(|(was, now)| {
            if to < from {
                now > was
            } else {
                past(now) < past(was)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    #[cfg(not(target_family = "wasm"))]
    mod property_going;
}
