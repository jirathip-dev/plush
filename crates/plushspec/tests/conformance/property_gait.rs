use super::cycles::{config, finite};
use super::overlay::gait;
use plushspec::{PlushGait, gait_fraction, sample_gait, walking_pose};
use proptest::prelude::*;

fn walk(stride_length: f32) -> PlushGait {
    PlushGait {
        stride_length,
        ..gait()
    }
}

fn any_gait() -> impl Strategy<Value = PlushGait> {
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
    #![proptest_config(config())]

    #[test]
    fn a_walk_fraction_is_from_zero_to_under_one(
        stride in prop_oneof![0.01_f32..2.0, finite()],
        distance in finite(),
        bad in prop::sample::select(vec![f32::NAN, f32::INFINITY, f32::NEG_INFINITY]),
        none in -1.0_f32..=0.0,
    ) {
        let at = gait_fraction(&walk(stride), distance);
        prop_assert!((0.0..1.0).contains(&at), "{distance} at {stride}: {at}");
        for (stride, distance) in [(stride, bad), (bad, distance), (none, distance)] {
            prop_assert!(zero(gait_fraction(&walk(stride), distance)));
        }
        for still in [walk(none), walk(f32::NAN)] {
            prop_assert!(zero(walking_pose(&still, distance, 1.0).foot_l_y));
        }
        let rest = sample_gait(&gait(), 0.0, 0.0);
        prop_assert_eq!(walking_pose(&gait(), 0.0, bad), rest);
    }

    #[test]
    fn a_step_back_from_the_start_is_at_the_end_of_the_cycle(
        stride in 0.01_f32..2.0,
        share in (-40.0_f32..-4.0).prop_map(|power| 10.0_f32.powf(power)),
    ) {
        let at = gait_fraction(&walk(stride), -share * 4.0 * stride);
        prop_assert!(at > 0.999 && at < 1.0, "{share} at {stride}: {at}");
    }

    #[test]
    fn a_gait_at_speed_zero_is_the_rest_pose(
        gait in any_gait(),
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
        gait in any_gait(),
        phase in -1e4_f32..1e4,
        speed in -1.0_f32..10.0,
    ) {
        let g = sample_gait(&gait, phase, speed);
        prop_assert!(zero(g.foot_l_z + g.foot_r_z) && zero(g.arm_l_swing + g.arm_r_swing));
        prop_assert!(zero(g.foot_l_y.min(g.foot_r_y)));
        prop_assert!(g.foot_l_z.abs() <= gait.stride_length);
        prop_assert!(g.foot_l_y.max(g.foot_r_y) <= gait.step_height);
        prop_assert!(g.arm_l_swing.abs() <= gait.arm_swing);
        prop_assert!(g.torso_roll.abs() <= 0.085);
        prop_assert!(g.ear_bounce.abs() <= gait.ear_bounce);
        prop_assert!(g.tail_yaw.abs() <= gait.tail_sway);
        prop_assert!((0.0..=gait.body_bob + 1e-6).contains(&g.pelvis_y_offset));
    }
}
