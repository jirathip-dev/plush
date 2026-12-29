use plush_loom::Quadruped;
use proptest::prelude::*;

use super::cycles::{config, finite};

fn walker(cycle: f32) -> Quadruped {
    Quadruped {
        cycle,
        ..Quadruped::default()
    }
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_quadruped_fraction_is_from_zero_to_under_one(
        cycle in prop_oneof![0.01_f32..4.0, finite()],
        distance in finite(),
    ) {
        let at = walker(cycle).fraction(distance);
        prop_assert!((0.0..1.0).contains(&at), "{distance} at {cycle}: {at}");
    }

    #[test]
    fn a_step_back_from_the_start_is_at_the_end_of_the_cycle(
        cycle in 0.01_f32..4.0,
        share in (-40.0_f32..-4.0).prop_map(|power| 10.0_f32.powf(power)),
    ) {
        let at = walker(cycle).fraction(-share * cycle);
        prop_assert!(at > 0.999 && at < 1.0, "{share} at {cycle}: {at}");
    }
}
