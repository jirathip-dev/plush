use plushspec::walk::{Feet, Ground, GroundPoint, Level, Stance, Walk, Walker};
use plushspec::{Plush, PlushRigPose};
use std::cell::Cell;

pub(super) const DT: f32 = 1.0 / 60.0;
pub(super) const SPOT: [f32; 2] = [0.4, 1.5];
pub(super) const TURN_FROM: f32 = -1.6;
pub(super) const TURN_TO: [f32; 2] = [-0.3, 0.75];

struct Ramp;

impl Ground for Ramp {
    fn at(&self, x: f32, z: f32) -> GroundPoint {
        GroundPoint {
            height: 0.05 * x + 0.12 * z,
            slope: [0.05, 0.12],
        }
    }
}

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
    [("level", &Level(0.0)), ("ramp", &Ramp), ("kerb", &Kerb)]
}

pub(super) fn walked(plush: &Plush, ground: &dyn Ground, steps: usize) -> Vec<Stance> {
    stances(Walker::new(plush, [0.0, 0.0], 0.0), SPOT, ground, steps)
}

pub(super) fn turned(plush: &Plush, ground: &dyn Ground, steps: usize) -> Vec<Stance> {
    let walker = Walker::new(plush, [0.0, 0.0], TURN_FROM);
    stances(walker, TURN_TO, ground, steps)
}

fn stances(mut walker: Walker, spot: [f32; 2], ground: &dyn Ground, steps: usize) -> Vec<Stance> {
    let pose = PlushRigPose::default();
    let walk = Walk {
        towards: Some(spot),
        pose: &pose,
        feet: Feet::Placed,
    };
    (0..steps).map(|_| walker.step(DT, &walk, ground)).collect()
}
