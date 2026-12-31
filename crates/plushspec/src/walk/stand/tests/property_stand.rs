use super::*;
use crate::tests::cycles::config;
use crate::tests::{Figure, fail, neutral};
use crate::walk::legs::HIT;
use crate::walk::tests::{Slope, slope};
use crate::walk::{Feet, Level, Walk};
use proptest::prelude::*;

#[derive(Debug, Clone, Copy)]
enum Ask {
    To([f32; 2]),
    Stand,
    Sit,
}

const HAIR: f32 = 1e-5;
const SINK: f32 = 1e-3;
const SLOPE: (f32, f32, f32) = (0.2, 0.0, 1e-4);

struct Stairs(f32, f32);

impl Ground for Stairs {
    fn at(&self, _x: f32, z: f32) -> GroundPoint {
        let (height, slope) = (self.0 * (z / self.1).floor(), [0.0; 2]);
        GroundPoint { height, slope }
    }
}

fn never_sinks(
    ground: &dyn Ground,
    (stride, y, most): (f32, f32, f32),
    (at, heading): ([f32; 2], f32),
    asks: &[(Ask, usize)],
    ticks: Vec<f32>,
) -> Result<(), TestCaseError> {
    let Figure { rig, mut gait } = neutral().map_err(fail)?;
    gait.stride_length = stride;
    let pose = PlushRigPose {
        y,
        ..PlushRigPose::default()
    };
    let mut walker = Walker::new(&rig, gait, at, heading);
    let rest = walker.legs.ankle_rest_height();
    let asks = asks.iter().cycle();
    let asks = asks.flat_map(|(ask, steps)| std::iter::repeat_n(*ask, *steps));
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
        let stance = walker.step(dt, &walk, ground);
        if feet == Feet::AsPosed {
            continue;
        }
        let gaps = rig.skeleton(&stance.pose, 0.0, 0.0).shoe.map(|shoe| {
            let [x, y, z] = stance.place.world.then(&shoe).origin;
            [-HAIR, 0.0, HAIR].map(|hair| y - rest - ground.at(x, z + hair).height)
        });
        let is_out = |gaps: &[f32; 3]| gaps.iter().any(|gap| *gap >= -most);
        let stands = |gaps: &[f32; 3]| gaps.iter().any(|gap| gap.abs() < 1e-3);
        prop_assert!(gaps.iter().all(is_out), "step {step}: {gaps:?}");
        prop_assert!(gaps.iter().any(stands), "step {step}: {gaps:?}");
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

fn held(ask: impl Strategy<Value = Ask>) -> impl Strategy<Value = (Ask, usize)> {
    (ask, 5_usize..40)
}

fn ticks() -> impl Strategy<Value = Vec<f32>> {
    prop::collection::vec(0.0_f32..0.05, 90)
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_walk_whose_target_moves_or_that_stands_and_sits_never_puts_a_foot_below_the_ground(
        ground in slope(),
        heading in -3.0_f32..3.0,
        asks in prop_oneof![
            prop::collection::vec(held(spot().prop_map(Ask::To)), 1..6),
            prop::collection::vec(held(ask()), 2..6),
        ],
        ticks in ticks(),
    ) {
        never_sinks(&ground, SLOPE, ([0.0; 2], heading), &asks, ticks)?;
    }

    #[test]
    fn no_foot_goes_into_a_step_however_a_figure_walks_turns_stops_and_crouches(
        rise in 0.0_f32..0.081,
        tread in 0.25_f32..0.5,
        stride in 0.08_f32..0.25,
        at in prop::array::uniform2(-0.3_f32..0.3),
        y in -0.06_f32..0.0,
        heading in -3.0_f32..3.0,
        asks in prop::collection::vec(held(ask()), 1..6),
        ticks in ticks(),
    ) {
        never_sinks(&Stairs(rise, tread), (stride, y, SINK), (at, heading), &asks, ticks)?;
    }
}

#[test]
fn bug_183_a_long_stride_that_turns_and_stops_on_stairs_stands_and_never_sinks()
-> Result<(), TestCaseError> {
    let stairs = Stairs(0.08, 0.25);
    let asks = [
        (Ask::To([0.0, 2.0]), 25),
        (Ask::To([-1.0, -1.0]), 29),
        (Ask::To([1.0, 1.0]), 26),
        (Ask::Stand, 40),
    ];
    for heading in [-2.9, -2.8, -2.0, 0.0, 1.5, 2.9] {
        for dt in [0.025, 1.0 / 60.0] {
            let start = ([0.0, 0.1], heading);
            never_sinks(&stairs, (0.25, 0.0, SINK), start, &asks, vec![dt; 120])?;
        }
    }
    Ok(())
}

#[test]
fn bug_91_standing_up_on_a_slope_keeps_every_foot_out_of_the_ground() -> Result<(), TestCaseError> {
    for rise in [[-0.15, 0.0], [0.15, 0.0], [0.4, -0.4], [-0.3, 0.2]] {
        let ground = Slope { height: 0.0, rise };
        let asks = [(Ask::Sit, 15), (Ask::To([0.0, 2.0]), 30)];
        never_sinks(&ground, SLOPE, ([0.0; 2], 0.0), &asks, vec![1.0 / 60.0; 90])?;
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
                    let asks = [(Ask::To([0.0, far]), steps)];
                    never_sinks(&ground, SLOPE, ([0.0; 2], heading), &asks, vec![dt; steps])?;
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

#[test]
fn a_rise_no_higher_than_an_answer_is_off_by_is_no_step() -> Result<(), TestCaseError> {
    let Figure { rig, gait } = neutral().map_err(fail)?;
    let walker = Walker::new(&rig, gait, [0.0; 2], 0.0);
    let aim = [0.0, -0.2, 0.0];
    let hip = [0.0, walker.legs.ankle_rest_height() + 0.15, 0.0];
    let [mut foot, _] = walker.feet;
    let foot = [foot.lift([0.0; 2], 0.0, 0.0, &Level(0.0))];
    let (figure, drop, top) = (0.0, 0.2, 0.0);
    let heights = Heights { figure, drop, top };
    for (rise, raised) in [(0.0, 0.05), (STEP, 0.05), (1.1 * STEP, 0.0)] {
        let mut leg = walker.aimed(&[(hip, add(hip, aim))], &foot, 0.0);
        let raise = walker.clear(&mut leg, &foot, &heights, &Level(rise));
        prop_assert!((raise - raised).abs() < 2.0 * STEP, "{rise}: {raise}");
    }
    let beside = add(walker.legs.end([0.0; 3]), [HIT, 0.0, 0.0]);
    prop_assert!(!walker.legs.hits([0.0; 3], beside));
    Ok(())
}
