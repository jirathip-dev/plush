use proptest::prelude::*;

use crate::gesture::tests::any::{config, finite, lowest};
use crate::{Idle, Look, Quadruped};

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

    #[test]
    fn a_walk_keeps_two_paws_put_and_a_stand_all_four(
        gone in 0.0_f32..4.0,
        step in 0.001_f32..0.002,
        seconds in 0.0_f32..20.0,
    ) {
        let rig = Quadruped::default();
        let idle = Idle::sample(seconds, 0.0);
        let mut was = rig.walking(gone, 1.0, idle);
        let mut before = rig.articulate(&was, &Look::default());
        for n in 1..=200_u16 {
            let now = rig.walking(gone + f32::from(n) * step, 1.0, idle);
            let paws = now.feet.iter().zip(was.feet);
            let planted = paws.filter(|(now, was)| now.y <= 0.0 && was.y <= 0.0);
            let slid: Vec<f32> = planted.map(|(now, was)| (was.z - now.z - step).abs()).collect();
            prop_assert!(slid.len() >= 2 && slid.iter().all(|slid| *slid < 1e-4), "{slid:?}");
            let after = rig.articulate(&now, &Look::default());
            prop_assert!(lowest(&after, |_| true) > -1e-4);
            let mut parts = after.parts.iter().zip(&before.parts);
            prop_assert!(parts.all(|(now, was)| now.local.w_axis.distance(was.local.w_axis) < 0.03));
            (was, before) = (now, after);
        }
        let rest = rig.standing(Idle::default()).feet;
        prop_assert_eq!(rig.standing(idle).feet, rest);
        prop_assert_eq!(rig.walking(f32::NAN, f32::NAN, idle).feet, rest);
    }
}
