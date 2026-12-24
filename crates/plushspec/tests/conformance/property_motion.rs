use super::load_neutral_plush;
use super::property_files::{config, fail};
use plushspec::walk::{Feet, Ground, GroundPoint, Walk, Walker};
use plushspec::{PlushGait, PlushRigPose, sample_gait};
use proptest::prelude::*;
use proptest::test_runner::TestCaseError;

#[derive(Debug, Clone, Copy)]
struct Slope {
    height: f32,
    rise: [f32; 2],
}

impl Ground for Slope {
    fn at(&self, x: f32, z: f32) -> GroundPoint {
        GroundPoint {
            height: self.height + self.rise[0] * x + self.rise[1] * z,
            slope: self.rise,
        }
    }
}

fn slope() -> impl Strategy<Value = Slope> {
    (-1.0_f32..1.0, -0.15_f32..0.15, -0.15_f32..0.15).prop_map(|(height, x, z)| Slope {
        height,
        rise: [x, z],
    })
}

fn gait() -> impl Strategy<Value = PlushGait> {
    (prop::array::uniform6(0.0_f32..2.0), 0.0_f32..=1.0).prop_map(|(v, hop_bias)| PlushGait {
        stride_length: v[0],
        step_height: v[1],
        hop_bias,
        body_bob: v[2],
        arm_swing: v[3],
        ear_bounce: v[4],
        tail_sway: v[5],
        pace: 0.62,
    })
}

fn zero(v: f32) -> bool {
    v.abs() <= 0.0
}

proptest! {
    #![proptest_config(config(256))]

    #[test]
    fn a_gait_at_speed_zero_is_the_rest_pose(
        gait in gait(),
        phase in -1e4_f32..1e4,
        speed in -10.0_f32..=0.0,
    ) {
        let g = sample_gait(&gait, phase, speed);
        prop_assert!([g.foot_l_z, g.foot_r_z, g.foot_l_y, g.foot_r_y].into_iter().all(zero));
        prop_assert!([g.arm_l_swing, g.arm_r_swing, g.torso_roll].into_iter().all(zero));
        prop_assert!([g.pelvis_y_offset, g.ear_bounce, g.tail_yaw].into_iter().all(zero));
    }

    #[test]
    fn a_gait_mirrors_left_to_right_and_keeps_to_its_parameters(
        gait in gait(),
        phase in -1e4_f32..1e4,
        speed in -1.0_f32..10.0,
    ) {
        let g = sample_gait(&gait, phase, speed);
        prop_assert!(zero(g.foot_l_z + g.foot_r_z) && zero(g.arm_l_swing + g.arm_r_swing));
        prop_assert!(zero(g.foot_l_y.min(g.foot_r_y)));
        prop_assert!(g.foot_l_z.abs() <= gait.stride_length);
        prop_assert!(g.foot_l_y.max(g.foot_r_y) <= gait.step_height);
        prop_assert!(g.arm_l_swing.abs() <= gait.arm_swing);
        prop_assert!(g.ear_bounce.abs() <= gait.ear_bounce);
        prop_assert!(g.tail_yaw.abs() <= gait.tail_sway);
        prop_assert!((0.0..=gait.body_bob + 1e-6).contains(&g.pelvis_y_offset));
    }
}

fn never_sinks(
    ground: Slope,
    heading: f32,
    towards: [f32; 2],
    ticks: Vec<f32>,
) -> Result<(), TestCaseError> {
    let plush = load_neutral_plush().map_err(fail)?;
    let rig = &plush.spec().rig;
    let rest = rig.hip_joint[1] + rig.knee[1] + rig.ankle[1];
    let pose = PlushRigPose::default();
    let walk = Walk {
        towards: Some(towards),
        pose: &pose,
        feet: Feet::Placed,
    };
    let mut walker = Walker::new(&plush, [0.0, 0.0], heading);
    for (step, dt) in ticks.into_iter().enumerate() {
        let stance = walker.step(dt, &walk, &ground);
        for shoe in plush.skeleton(&stance.pose, [0.0, 0.0]).shoe {
            let [x, y, z] = stance.place.world.then(&shoe).origin;
            let floor = ground.at(x, z).height + rest;
            prop_assert!(
                y >= floor - 1e-4,
                "step {}: ankle {} under {}",
                step,
                y,
                floor
            );
        }
    }
    Ok(())
}

fn ticks() -> impl Strategy<Value = Vec<f32>> {
    prop::collection::vec(0.0_f32..0.05, 90)
}

proptest! {
    #![proptest_config(config(32))]

    #[test]
    fn a_walk_facing_its_target_never_puts_a_foot_below_the_ground(
        ground in slope(),
        heading in -3.0_f32..3.0,
        far in 0.0_f32..3.0,
        ticks in ticks(),
    ) {
        never_sinks(ground, heading, [far * heading.sin(), far * heading.cos()], ticks)?;
    }
}
