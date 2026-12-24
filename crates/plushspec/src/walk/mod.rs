mod foot;
mod ground;
mod legs;
#[cfg(kani)]
mod proofs;
#[cfg(test)]
mod tests;

use crate::body::math::V3;
use crate::gait::{GaitPose, sample_gait};
use crate::plush::Plush;
use crate::rig::{Frame, Placement, PlushRigPose, ry};
use crate::types::PlushGait;
use foot::{Foot, Footing};
use legs::Legs;

pub use ground::{Ground, GroundPoint, Level};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const ARRIVE: f32 = 0.03;
const EASE: f32 = 0.25;
const SETTLE: f32 = 0.25;
const TURN: f32 = PI;
const TILT: f32 = PI / 6.0;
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

/// A figure walking (MATH.md §5): where it stands, its heading and phase, and each foot.
#[derive(Debug, Clone, PartialEq)]
pub struct Walker {
    gait: PlushGait,
    legs: Legs,
    at: [f32; 2],
    heading: f32,
    phase: f32,
    speed: f32,
    feet: [Foot; 2],
}

impl Walker {
    /// A figure standing at `at` (x, z), facing `heading` (radians about +y; 0 faces +z).
    #[must_use]
    pub fn new(plush: &Plush, at: [f32; 2], heading: f32) -> Self {
        let legs = Legs::of(&plush.spec().rig);
        let mut walker = Self {
            gait: plush.spec().gait,
            legs,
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
            }; 2],
        };
        let spots = SIDES.map(|s| walker.spot(s, 0.0));
        for (foot, xz) in walker.feet.iter_mut().zip(spots) {
            foot.xz = xz;
        }
        walker
    }

    /// One step of `dt` seconds towards `walk.towards`, asking `ground` at most three times.
    pub fn step(&mut self, dt: f32, walk: &Walk, ground: &dyn Ground) -> Stance {
        let dt = dt.max(0.0);
        let target = walk.towards.filter(|t| distance(self.at, *t) > ARRIVE);
        match target {
            Some(t) => self.walk_to(t, dt),
            None => self.settle(dt),
        }
        let gait = sample_gait(&self.gait, self.phase, self.speed);
        let view = walk.pose.view.to_radians();
        let (pose, height) = match walk.feet {
            Feet::Placed => self.placed(walk.pose, &gait, ground),
            Feet::AsPosed => (walk.pose.clone(), self.as_posed(ground)),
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

    fn walk_to(&mut self, t: [f32; 2], dt: f32) {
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
        self.phase = (self.phase + moved * self.cycle()).rem_euclid(TAU);
    }

    fn settle(&mut self, dt: f32) {
        if self.speed <= 0.0 || self.cycle() <= 0.0 {
            self.speed = 0.0;
            return;
        }
        self.speed = (self.speed - dt / EASE).max(SETTLE);
        let next = self.phase + self.speed * self.gait.pace * dt * self.cycle();
        let landing = ((self.phase - FRAC_PI_2) / PI)
            .floor()
            .mul_add(PI, PI + FRAC_PI_2);
        if next >= landing {
            self.phase = landing.rem_euclid(TAU);
            self.speed = 0.0;
        } else {
            self.phase = next;
        }
    }

    fn cycle(&self) -> f32 {
        if self.gait.stride_length > 0.0 {
            TAU / (4.0 * self.gait.stride_length)
        } else {
            0.0
        }
    }

    fn spot(&self, side: f32, ahead: f32) -> [f32; 2] {
        let [x, z] = self.legs.rest(side);
        let (sin, cos) = self.heading.sin_cos();
        [
            self.at[0] + x * cos + (z + ahead) * sin,
            self.at[1] - x * sin + (z + ahead) * cos,
        ]
    }

    fn as_posed(&mut self, ground: &dyn Ground) -> f32 {
        let under = ground.at(self.at[0], self.at[1]).height;
        let spots = SIDES.map(|s| self.spot(s, 0.0));
        for (foot, xz) in self.feet.iter_mut().zip(spots) {
            *foot = Foot {
                xz,
                height: Some(under),
                planted: true,
                ..*foot
            };
        }
        under
    }

    fn placed(
        &mut self,
        asked: &PlushRigPose,
        gait: &GaitPose,
        ground: &dyn Ground,
    ) -> (PlushRigPose, f32) {
        let footings = self.footings(gait, ground);
        let mut pose = swung(asked, gait);
        let height = self.stand(&mut pose, &footings);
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
        let sides = lifts.into_iter().zip(own).zip(swing).zip(lands);
        self.feet
            .iter_mut()
            .zip(sides)
            .map(|(foot, (((lift, own), u), land))| {
                if lift > 0.0 {
                    foot.lift(land, u, lift, ground)
                } else {
                    foot.plant(own, u, ground)
                }
            })
            .collect()
    }

    fn stand(&self, pose: &mut PlushRigPose, footings: &[Footing]) -> f32 {
        let base = footings.iter().map(|f| f.ground).sum::<f32>() / 2.0;
        let (sin, cos) = self.heading.sin_cos();
        let rest = self.legs.ankle_rest_height();
        let aims: Vec<(V3, V3)> = SIDES
            .iter()
            .zip(footings)
            .map(|(s, f)| {
                let dx = f.point[0] - self.at[0];
                let dz = f.point[2] - self.at[1];
                let hip = [
                    s * self.legs.hip[0],
                    pose.y + self.legs.hip[1],
                    self.legs.hip[2],
                ];
                let ankle = [
                    dx * cos - dz * sin,
                    f.point[1] + rest - base,
                    dx * sin + dz * cos,
                ];
                (hip, ankle)
            })
            .collect();
        let drop = aims
            .iter()
            .zip(footings)
            .filter(|(_, f)| f.planted)
            .map(|((hip, ankle), _)| self.legs.drop(*hip, *ankle))
            .fold(0.0, f32::max);
        let legs: Vec<[f32; 3]> = aims
            .iter()
            .map(|(hip, ankle)| {
                self.legs.solve([
                    ankle[0] - hip[0],
                    ankle[1] + drop - hip[1],
                    ankle[2] - hip[2],
                ])
            })
            .collect();
        if let ([left, right], [fl, fr]) = (legs.as_slice(), footings) {
            pose.leg_l = [left[0].to_degrees(), left[1].to_degrees()];
            pose.leg_r = [right[0].to_degrees(), right[1].to_degrees()];
            pose.knee_l = left[2].to_degrees();
            pose.knee_r = right[2].to_degrees();
            pose.ankle_l = tilt(fl.slope, self.heading).to_degrees();
            pose.ankle_r = tilt(fr.slope, self.heading).to_degrees();
        }
        base - drop
    }
}

fn swung(asked: &PlushRigPose, gait: &GaitPose) -> PlushRigPose {
    let mut pose = asked.clone();
    pose.y += gait.pelvis_y_offset;
    pose.roll += gait.torso_roll.to_degrees();
    pose.arm_l[0] += gait.arm_l_swing.to_degrees();
    pose.arm_r[0] += gait.arm_r_swing.to_degrees();
    pose.tail += gait.tail_yaw.to_degrees();
    pose
}

fn tilt(slope: [f32; 2], heading: f32) -> f32 {
    let [fx, fz] = forward(heading);
    (-slope[0].mul_add(fx, slope[1] * fz).atan()).clamp(-TILT, TILT)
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
