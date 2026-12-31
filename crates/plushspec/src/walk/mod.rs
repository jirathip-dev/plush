mod foot;
mod ground;
mod legs;
mod posed;
#[cfg(kani)]
mod proofs;
mod stand;
#[cfg(test)]
mod tests;

use crate::gait::{GaitPose, sample_gait};
use crate::math::V3;
use crate::rig::{Frame, Idle, Placement, PlushRigPose, PlushRigSpec, overlay, ry};
use crate::types::PlushGait;
use foot::{Foot, Footing, Tether};
use legs::Legs;

pub use ground::{Ground, GroundPoint, Level};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const ARRIVE: f32 = 0.03;
const EASE: f32 = 0.25;
const SETTLE: f32 = 0.25;
const TURN: f32 = PI;
const HURRY: f32 = 2.0;
const LANDS_L: f32 = FRAC_PI_2;
const LANDS_R: f32 = PI + FRAC_PI_2;
const SIDES: [f32; 2] = [-1.0, 1.0];

/// How the legs are drawn: planted on the ground, or as the pose has them (a sit, a lie).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feet {
    Placed,
    AsPosed,
}

/// One step's ask: the spot to walk to, the pose to walk in, and the feet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Walk<'a> {
    pub towards: Option<[f32; 2]>,
    pub pose: &'a PlushRigPose,
    pub feet: Feet,
}

/// The figure after a step: where it stands, its pose, its ears' bounce and its speed.
#[derive(Debug, Clone, PartialEq)]
pub struct Stance {
    pub place: Placement,
    pub pose: PlushRigPose,
    pub ears: f32,
    pub speed: f32,
    pub arrived: bool,
}

/// A figure walking (MATH.md §2.1): where it stands, its heading and phase, and each foot.
#[derive(Debug, Clone, PartialEq)]
pub struct Walker {
    gait: PlushGait,
    legs: Legs,
    spread: f32,
    least: f32,
    at: [f32; 2],
    heading: f32,
    phase: f32,
    speed: f32,
    feet: [Foot; 2],
    slept: Option<f32>,
    lag: f32,
}

impl Walker {
    /// A figure with this rig and gait, standing at `at` (x, z), facing `heading` (radians about +y; 0 faces +z).
    #[must_use]
    pub fn new(rig: &PlushRigSpec, gait: PlushGait, at: [f32; 2], heading: f32) -> Self {
        let legs = Legs::of(rig);
        let mut walker = Self {
            gait,
            legs,
            spread: legs.spread(),
            least: legs.least(),
            at,
            heading,
            phase: 0.0,
            speed: 0.0,
            feet: [Foot {
                xz: at,
                height: None,
                planted: true,
                from: [0.0; 3],
                to: [0.0; 3],
                start: 0.0,
                lead: 0.0,
            }; 2],
            slept: None,
            lag: 0.0,
        };
        let spots = SIDES.map(|s| walker.spot(s, 0.0));
        for (foot, xz) in walker.feet.iter_mut().zip(spots) {
            foot.xz = xz;
        }
        walker
    }

    /// One step of `dt` seconds towards `walk.towards`, asking `ground` at most four times.
    pub fn step(&mut self, dt: f32, walk: &Walk, ground: &dyn Ground) -> Stance {
        let dt = dt.max(0.0);
        let target = walk.towards.filter(|t| distance(self.at, *t) > ARRIVE);
        match target {
            Some(t) => self.walk_to(t, dt, walk.feet),
            None => self.settle(dt, walk.feet),
        }
        let gait = sample_gait(&self.gait, self.phase, self.speed);
        let view = walk.pose.view.to_radians();
        let (pose, height) = match walk.feet {
            Feet::Placed => self.placed(dt, walk.pose, &gait, ground),
            Feet::AsPosed => (walk.pose.clone(), self.as_posed(walk.pose.y, ground)),
        };
        let world =
            Frame::t([self.at[0], height, self.at[1]]).then(&Frame::r(ry(self.heading - view)));
        Stance {
            place: Placement {
                world,
                squash: pose.squash,
            },
            pose,
            ears: gait.ear_bounce,
            speed: self.speed,
            arrived: target.is_none(),
        }
    }

    fn walk_to(&mut self, t: [f32; 2], dt: f32, feet: Feet) {
        let d = distance(self.at, t);
        let way = (t[0] - self.at[0]).atan2(t[1] - self.at[1]);
        let turn = wrap(way - self.heading).clamp(-TURN * dt, TURN * dt);
        self.heading = wrap(self.heading + turn);
        let facing = wrap(way - self.heading).cos().max(0.0);
        let want = facing * (d / (self.gait.pace * EASE)).min(1.0);
        self.speed += (want - self.speed).clamp(-dt / EASE, dt / EASE);
        let moved = (self.speed * self.gait.pace * dt).min(d);
        let [fx, fz] = forward(self.heading);
        self.at = [self.at[0] + fx * moved, self.at[1] + fz * moved];
        let rate = match feet {
            Feet::Placed => self.hurried(),
            Feet::AsPosed => self.cycle(),
        };
        self.phase = (self.phase + moved * rate).rem_euclid(TAU);
        for foot in &mut self.feet {
            foot.lead -= moved;
        }
    }

    fn settle(&mut self, dt: f32, feet: Feet) {
        if self.speed <= 0.0 || self.cycle() <= 0.0 {
            self.speed = 0.0;
            return;
        }
        if feet == Feet::AsPosed || self.slept.is_some() {
            self.phase = if self.left_stands() { LANDS_L } else { LANDS_R };
            self.speed = 0.0;
            return;
        }
        self.speed = (self.speed - dt / EASE).max(SETTLE);
        let next = self.phase + self.speed * self.gait.pace * dt * self.cycle();
        let landing = self.landing();
        if next >= landing {
            self.phase = if landing > TAU { LANDS_L } else { landing };
            self.speed = 0.0;
        } else {
            self.phase = next;
        }
    }

    fn left_stands(&self) -> bool {
        (LANDS_L..LANDS_R).contains(&self.phase)
    }

    fn cycle(&self) -> f32 {
        if self.gait.stride_length > 0.0 {
            TAU / (4.0 * self.gait.stride_length)
        } else {
            0.0
        }
    }

    fn landing(&self) -> f32 {
        [LANDS_L, LANDS_R]
            .into_iter()
            .find(|landing| self.phase < *landing)
            .unwrap_or(TAU + LANDS_L)
    }

    fn hurried(&self) -> f32 {
        let left = self.landing() - self.phase;
        let [l, r] = &self.feet;
        let stood = if self.left_stands() { l } else { r };
        let room = self.gait.stride_length + stood.lead;
        let cycle = self.cycle();
        if left < room * HURRY * cycle {
            (left / room).max(cycle)
        } else {
            HURRY * cycle
        }
    }

    fn spot(&self, side: f32, ahead: f32) -> [f32; 2] {
        let [x, z] = self.legs.rest(side);
        self.beside([x, z + ahead])
    }

    fn beside(&self, [x, z]: [f32; 2]) -> [f32; 2] {
        let (sin, cos) = self.heading.sin_cos();
        [
            self.at[0] + x * cos + z * sin,
            self.at[1] - x * sin + z * cos,
        ]
    }

    fn placed(
        &mut self,
        dt: f32,
        asked: &PlushRigPose,
        gait: &GaitPose,
        ground: &dyn Ground,
    ) -> (PlushRigPose, f32) {
        let footings = self.footings(gait, ground);
        self.level(dt, gait.pelvis_y_offset, &footings);
        let mut pose = overlay(asked, gait, Idle::default());
        let height = self.stand(&mut pose, &footings, ground);
        (pose, height)
    }

    fn footings(&mut self, gait: &GaitPose, ground: &dyn Ground) -> Vec<Footing> {
        let lifts = [gait.foot_l_y, gait.foot_r_y];
        let cos = self.phase.cos();
        let own = [cos.is_sign_positive(), cos.is_sign_negative()];
        let swing = [
            f32::midpoint(self.phase.sin(), 1.0),
            f32::midpoint(1.0, -self.phase.sin()),
        ];
        let ahead = self.gait.stride_length * self.speed;
        let lands = SIDES.map(|s| self.spot(s, ahead));
        let tethers = SIDES.map(|s| Tether {
            spot: self.spot(s, 0.0),
            forward: forward(self.heading),
            stride: self.gait.stride_length,
            hip: self.beside([s * self.legs.hip[0], self.legs.hip[2]]),
            reach: self.legs.reach(),
            spread: self.spread,
        });
        let sides = lifts
            .into_iter()
            .zip(own)
            .zip(swing)
            .zip(lands)
            .zip(tethers);
        self.feet
            .iter_mut()
            .zip(sides)
            .map(|(foot, ((((lift, own), u), land), tether))| {
                if lift > 0.0 {
                    foot.lift(land, u, lift, ground)
                } else {
                    foot.plant(own, u, &tether, ground)
                }
            })
            .collect()
    }
}

fn forward(heading: f32) -> [f32; 2] {
    let (sin, cos) = heading.sin_cos();
    [sin, cos]
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

pub(super) fn wrap(angle: f32) -> f32 {
    (PI + angle).rem_euclid(TAU) - PI
}
