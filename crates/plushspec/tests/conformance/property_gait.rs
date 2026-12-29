use super::cycles::{config, finite};
use plushspec::{PlushGait, gait_fraction};
use proptest::prelude::*;

fn walk(stride_length: f32) -> PlushGait {
    PlushGait {
        stride_length,
        step_height: 0.1,
        hop_bias: 0.0,
        body_bob: 0.0,
        arm_swing: 0.0,
        ear_bounce: 0.0,
        tail_sway: 0.0,
        pace: 1.0,
    }
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_walk_fraction_is_from_zero_to_under_one(
        stride in prop_oneof![0.01_f32..2.0, finite()],
        distance in finite(),
    ) {
        let at = gait_fraction(&walk(stride), distance);
        prop_assert!((0.0..1.0).contains(&at), "{distance} at {stride}: {at}");
    }

    #[test]
    fn a_step_back_from_the_start_is_at_the_end_of_the_cycle(
        stride in 0.01_f32..2.0,
        share in (-40.0_f32..-4.0).prop_map(|power| 10.0_f32.powf(power)),
    ) {
        let at = gait_fraction(&walk(stride), -share * 4.0 * stride);
        prop_assert!(at > 0.999 && at < 1.0, "{share} at {stride}: {at}");
    }
}
