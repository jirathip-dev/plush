use proptest::prelude::*;

use crate::count::tests::any::{config, number};
use crate::toy::walk::tests::stepping;
use crate::toy::{Going, Moves};

const SLACK: f32 = 1e-4;

prop_compose! {
    fn moves()(
        time in 0.0_f32..1000.0,
        gone in 0.0_f32..1000.0,
        pace in 0.0_f32..20.0,
        air in prop::option::of(-30.0_f32..30.0),
        swims in any::<bool>(),
    ) -> Moves {
        Moves { time, gone, pace, air, swims }
    }
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn every_way_to_get_about_shows_by_a_share_whatever_comes(
        steps in prop::collection::vec((moves(), number()), 1..40),
    ) {
        let (stride, mut going) = (stepping(0.3), Going::default());
        for (moves, dt) in &steps {
            going.step(&stride, moves, *dt);
            let shares = [going.walk, going.run, going.air, going.swim, going.strides()];
            let shares = shares.into_iter().chain([going.phase, going.paddle]);
            for share in shares {
                prop_assert!((-SLACK..=1.0 + SLACK).contains(&share), "{going:?}");
            }
            prop_assert!(going.climb.abs() <= 1.0 + SLACK, "{going:?}");
        }
    }

    #[test]
    fn no_foot_comes_down_while_a_toy_stands(
        step in 0.01_f32..2.0,
        gone in number(),
        runs in any::<bool>(),
    ) {
        let (stride, mut going) = (stepping(step), Going::default());
        going.step(&stride, &Moves { gone, ..Moves::default() }, 0.1);
        prop_assert!(!stride.lands([gone, gone], runs) && !going.lands());
    }

    #[test]
    fn a_step_is_as_long_in_one_frame_as_in_many(
        paces in prop::collection::vec(0.0_f32..6.0, 1..8),
        dt in 0.001_f32..0.5,
        parts in 2_u8..12,
    ) {
        let mut ways = [1, parts].map(|parts| (Going::default(), parts));
        let mut from = 0.0;
        for pace in paces {
            for (going, parts) in &mut ways {
                let dt = dt / f32::from(*parts);
                for part in 1..=*parts {
                    let gone = from + pace * dt * f32::from(part);
                    going.step(&stepping(0.3), &Moves { gone, pace, ..Moves::default() }, dt);
                }
            }
            from += pace * dt;
            let [one, many] = ways.map(|(going, _)| going.phase);
            let gap = (one - many + 0.5).rem_euclid(1.0) - 0.5;
            prop_assert!(gap.abs() < 1e-3, "{one} {many} at {pace}");
        }
    }
}
