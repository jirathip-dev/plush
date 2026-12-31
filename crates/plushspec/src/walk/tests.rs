use super::foot::Foot;
use super::legs::Legs;
use super::{FRAC_PI_2, Feet, Ground, GroundPoint, Level, PI, TAU, Walker};
use crate::tests::{Figure, neutral};
use proptest::prelude::*;

mod property_walk;

#[derive(Debug, Clone, Copy)]
pub(super) struct Slope {
    pub(super) height: f32,
    pub(super) rise: [f32; 2],
}

impl Ground for Slope {
    fn at(&self, x: f32, z: f32) -> GroundPoint {
        let (height, slope) = (self.height + self.rise[0] * x + self.rise[1] * z, self.rise);
        GroundPoint { height, slope }
    }
}

pub(super) fn slope() -> impl Strategy<Value = Slope> {
    let rise = prop::array::uniform2(-0.15_f32..0.15);
    (-1.0_f32..1.0, rise).prop_map(|(height, rise)| Slope { height, rise })
}

fn close(got: f32, want: f32) {
    assert!((got - want).abs() < 1e-5, "{got} not {want}");
}

fn legs(knee: [f32; 3], ankle: [f32; 3]) -> serde_json::Result<Legs> {
    let mut rig = neutral()?.rig;
    (rig.knee, rig.ankle) = (knee, ankle);
    Ok(Legs::of(&rig))
}

#[test]
fn a_leg_with_nothing_to_bend_keeps_its_knee_straight() -> serde_json::Result<()> {
    let [_, _, knee] = legs([0.1, 0.0, 0.0], [0.1, 0.0, 0.0])?.solve([0.05, 0.0, 0.0]);
    close(knee, 0.0);
    Ok(())
}

#[test]
fn a_leg_along_the_pitch_axis_does_not_roll() -> serde_json::Result<()> {
    let [_, roll, _] = legs([0.0, 0.0, 0.2], [0.0, 0.0, 0.2])?.solve([-0.1, 0.0, 0.4]);
    close(roll, 0.0);
    Ok(())
}

#[test]
fn of_two_equal_rolls_the_leg_takes_the_negative_one() -> serde_json::Result<()> {
    let [_, roll, _] = legs([0.1, 0.0, 0.0], [0.1, 0.0, 0.0])?.solve([0.1, 0.0, 0.0]);
    close(roll, -PI / 3.0);
    Ok(())
}

#[test]
fn a_foot_lifted_at_the_end_of_its_swing_is_already_there() {
    let mut foot = Foot {
        xz: [1.0, 2.0],
        height: Some(0.5),
        planted: true,
        from: [0.0; 3],
        to: [0.0; 3],
        start: 0.0,
        lead: 0.0,
    };
    let footing = foot.lift([3.0, 5.0], 1.0, 0.25, &Level(0.75));
    assert_eq!(footing.point, [3.0, 1.0, 5.0]);
    assert_eq!(foot.from, [1.0, 0.5, 2.0]);
}

#[test]
fn a_step_that_ends_right_on_a_landing_stops_there() -> serde_json::Result<()> {
    let Figure { gait, rig } = neutral()?;
    let mut walker = Walker::new(&rig, gait, [0.0; 2], 0.0);
    let landing = FRAC_PI_2;
    walker.gait.stride_length = 1.0;
    walker.gait.pace = landing / (TAU / 4.0);
    (walker.phase, walker.speed) = (0.0, 0.25);
    let next = 0.25 * walker.gait.pace * 4.0 * walker.cycle();
    assert_eq!(next.to_bits(), landing.to_bits(), "the step ends on it");
    walker.settle(4.0, Feet::Placed);
    assert_eq!(walker.phase.to_bits(), landing.to_bits());
    assert_eq!(walker.speed.to_bits(), 0.0_f32.to_bits());
    Ok(())
}
