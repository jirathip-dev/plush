use proptest::prelude::*;

use crate::PoseBlender;
use crate::gesture::tests::any::{config, finite, pose};

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_blend_leaves_the_same_share_of_the_way_for_as_long_and_holds_on_bad_time(
        from in pose(),
        to in pose(),
        rate in prop_oneof![0.5_f32..20.0, -5.0_f32..=0.0, Just(f32::NAN), Just(f32::INFINITY)],
        ticks in prop::collection::vec(0.0_f32..0.1, 1..20),
        bad in prop_oneof![finite().prop_map(|dt| -dt.abs()), Just(f32::NAN), Just(f32::INFINITY)],
    ) {
        let mut blender = PoseBlender::new(from.clone(), rate);
        let mut left = 1.0;
        let sound = if rate.is_finite() && rate > 0.0 { rate } else { 8.0 };
        for dt in ticks {
            left *= (-sound * dt).exp();
            let now = blender.step(&to, dt).clone();
            let ways = [(now.y, from.y, to.y), (now.lean, from.lean, to.lean)];
            let arms = now.arm_l.iter().zip(from.arm_l).zip(to.arm_l);
            for (now, from, to) in arms.map(|((now, from), to)| (*now, from, to)).chain(ways) {
                prop_assert!((now - to - (from - to) * left).abs() < 1e-3, "{now} of {from} to {to}");
            }
            prop_assert_eq!((&now.eyes, now.mouth, now.tongue), (&to.eyes, to.mouth, to.tongue));
            prop_assert_eq!(blender.step(&to, bad), &now);
            prop_assert_eq!(blender.pose(), &now);
        }
    }
}
