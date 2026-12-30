use super::*;
use crate::tests::cycles::config;
use crate::tests::{Figure, fail, neutral};
use crate::walk::tests::{Slope, slope};
use crate::walk::{Feet, Level, Walk};
use proptest::prelude::*;

#[derive(Debug, Clone, Copy)]
enum Ask {
    To([f32; 2]),
    Stand,
    Sit,
}

fn never_sinks(
    ground: Slope,
    heading: f32,
    asks: &[Ask],
    ticks: Vec<f32>,
) -> Result<(), TestCaseError> {
    let Figure { rig, gait } = neutral().map_err(fail)?;
    let pose = PlushRigPose::default();
    let mut walker = Walker::new(&rig, gait, [0.0; 2], heading);
    let rest = walker.legs.ankle_rest_height();
    let asks = asks.iter().cycle().flat_map(|ask| [*ask; 15]);
    for ((step, dt), ask) in ticks.into_iter().enumerate().zip(asks) {
        let (towards, feet) = match ask {
            Ask::To(spot) => (Some(spot), Feet::Placed),
            Ask::Stand => (None, Feet::Placed),
            Ask::Sit => (None, Feet::AsPosed),
        };
        let walk = Walk {
            towards,
            pose: &pose,
            feet,
        };
        let stance = walker.step(dt, &walk, &ground);
        if feet == Feet::AsPosed {
            continue;
        }
        for shoe in rig.skeleton(&stance.pose, 0.0, 0.0).shoe {
            let [x, y, z] = stance.place.world.then(&shoe).origin;
            let floor = ground.at(x, z).height + rest;
            prop_assert!(y >= floor - 1e-4, "step {step}: ankle {y} under {floor}");
        }
    }
    Ok(())
}

fn spot() -> impl Strategy<Value = [f32; 2]> {
    prop::array::uniform2(-3.0_f32..3.0)
}

fn ask() -> impl Strategy<Value = Ask> {
    prop_oneof![
        3 => spot().prop_map(Ask::To),
        1 => Just(Ask::Stand),
        1 => Just(Ask::Sit),
    ]
}

fn ticks() -> impl Strategy<Value = Vec<f32>> {
    prop::collection::vec(0.0_f32..0.05, 90)
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_walk_whose_target_moves_never_puts_a_foot_below_the_ground(
        ground in slope(),
        heading in -3.0_f32..3.0,
        towards in prop::collection::vec(spot().prop_map(Ask::To), 1..6),
        ticks in ticks(),
    ) {
        never_sinks(ground, heading, &towards, ticks)?;
    }

    #[test]
    fn a_walk_that_stands_and_sits_never_puts_a_foot_below_the_ground(
        ground in slope(),
        heading in -3.0_f32..3.0,
        asks in prop::collection::vec(ask(), 2..6),
        ticks in ticks(),
    ) {
        never_sinks(ground, heading, &asks, ticks)?;
    }
}

#[test]
fn bug_91_standing_up_on_a_slope_keeps_every_foot_out_of_the_ground() -> Result<(), TestCaseError> {
    for rise in [[-0.15, 0.0], [0.15, 0.0], [0.4, -0.4], [-0.3, 0.2]] {
        let ground = Slope { height: 0.0, rise };
        let asks = [Ask::Sit, Ask::To([0.0, 2.0]), Ask::To([0.0, 2.0])];
        never_sinks(ground, 0.0, &asks, vec![1.0 / 60.0; 90])?;
    }
    Ok(())
}

#[test]
fn bug_91_a_sharp_turn_keeps_every_foot_out_of_the_ground() -> Result<(), TestCaseError> {
    for rise in [[0.0, 0.0], [0.0, 0.15], [0.15, -0.15]] {
        for heading in (-7_i8..=7).map(|i| 0.45 * f32::from(i)) {
            for far in [0.25, 0.5, 0.82, 2.0] {
                for (dt, steps) in [(1.0 / 60.0, 120), (0.05, 60)] {
                    let ground = Slope { height: 0.0, rise };
                    never_sinks(ground, heading, &[Ask::To([0.0, far])], vec![dt; steps])?;
                }
            }
        }
    }
    Ok(())
}

#[test]
fn bug_91_a_sharp_turn_does_not_drop_the_hips_to_the_floor() -> Result<(), TestCaseError> {
    let Figure { rig, gait } = neutral().map_err(fail)?;
    let pose = PlushRigPose::default();
    for heading in (-30_i8..=30).map(|i| 0.1 * f32::from(i)) {
        let walk = Walk {
            towards: Some([0.0, 0.5]),
            pose: &pose,
            feet: Feet::Placed,
        };
        let mut walker = Walker::new(&rig, gait, [0.0; 2], heading);
        let (ankle, joint) = (walker.legs.ankle_rest_height(), rig.hip_joint[1]);
        for step in 0..120 {
            let stance = walker.step(1.0 / 60.0, &walk, &Level(0.0));
            let hip = stance.place.world.origin[1] + stance.pose.y + joint;
            prop_assert!(
                hip >= ankle + 0.09,
                "heading {heading}, step {step}: hip at {hip}"
            );
        }
    }
    Ok(())
}
