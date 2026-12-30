use super::Figure;
use plushspec::PlushRigPose;
use plushspec::walk::{Feet, Ground, GroundPoint, Level, Stance, Walk, Walker};
use std::cell::Cell;

pub(super) const DT: f32 = 1.0 / 60.0;
pub(super) const SPOT: [f32; 2] = [0.4, 1.5];
pub(super) const TURN_FROM: f32 = -1.6;
pub(super) const TURN_TO: [f32; 2] = [-0.3, 0.75];

#[derive(Debug, Clone, Copy)]
pub(super) struct Slope {
    pub(super) height: f32,
    pub(super) rise: [f32; 2],
}

impl Ground for Slope {
    fn at(&self, x: f32, z: f32) -> GroundPoint {
        GroundPoint {
            height: self.height + self.rise[0] * x + self.rise[1] * z,
            slope: self.rise,
        }
    }
}

const RAMP: Slope = Slope {
    height: 0.0,
    rise: [0.05, 0.12],
};

struct Kerb;

impl Ground for Kerb {
    fn at(&self, _x: f32, z: f32) -> GroundPoint {
        GroundPoint {
            height: if z >= 0.7 { 0.05 } else { 0.0 },
            slope: [0.0, 0.0],
        }
    }
}

pub(super) struct Counting<'a> {
    pub(super) ground: &'a dyn Ground,
    pub(super) asked: Cell<u32>,
}

impl Ground for Counting<'_> {
    fn at(&self, x: f32, z: f32) -> GroundPoint {
        self.asked.set(self.asked.get() + 1);
        self.ground.at(x, z)
    }
}

pub(super) fn grounds() -> [(&'static str, &'static dyn Ground); 3] {
    [("level", &Level(0.0)), ("ramp", &RAMP), ("kerb", &Kerb)]
}

pub(super) fn walked(figure: &Figure, ground: &dyn Ground, steps: usize) -> Vec<Stance> {
    let walker = figure.walker([0.0, 0.0], 0.0);
    stances(walker, SPOT, ground, [DT].repeat(steps))
}

pub(super) fn turned(figure: &Figure, ground: &dyn Ground, steps: usize) -> Vec<Stance> {
    let walker = figure.walker([0.0, 0.0], TURN_FROM);
    stances(walker, TURN_TO, ground, [DT].repeat(steps))
}

pub(super) fn to(spot: [f32; 2], pose: &PlushRigPose) -> Walk<'_> {
    Walk {
        towards: Some(spot),
        pose,
        feet: Feet::Placed,
    }
}

pub(super) fn stances(
    mut walker: Walker,
    spot: [f32; 2],
    ground: &dyn Ground,
    ticks: Vec<f32>,
) -> Vec<Stance> {
    let pose = PlushRigPose::default();
    let steps = ticks.into_iter();
    steps
        .map(|dt| walker.step(dt, &to(spot, &pose), ground))
        .collect()
}
