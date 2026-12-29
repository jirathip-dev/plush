use super::stepping;
use crate::count::tests::any::{config, number};
use proptest::prelude::*;

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_walk_fraction_is_from_zero_to_under_one(
        step in prop_oneof![0.01_f32..2.0, number()],
        distance in number(),
    ) {
        let at = stepping(step).fraction(distance);
        prop_assert!((0.0..1.0).contains(&at), "{distance} at {step}: {at}");
    }

    #[test]
    fn a_step_back_from_the_start_is_at_the_end_of_the_walk(
        step in 0.01_f32..2.0,
        share in (-40.0_f32..-4.0).prop_map(|power| 10.0_f32.powf(power)),
    ) {
        let at = stepping(step).fraction(-share * 2.0 * step);
        prop_assert!(at > 0.999 && at < 1.0, "{share} at {step}: {at}");
    }
}
