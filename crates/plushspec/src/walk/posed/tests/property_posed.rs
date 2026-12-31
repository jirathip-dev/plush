use super::*;
use crate::rig::PlushRigPose;
use crate::tests::cycles::config;
use crate::tests::{Figure, fail, neutral};
use crate::walk::tests::slope;
use crate::walk::{Feet, Walk};
use proptest::prelude::*;

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_figure_gets_up_from_where_it_lay_with_its_feet_where_its_legs_fold_to_them(
        ground in slope(),
        glide in prop::option::of(prop::array::uniform2(-3.0_f32..3.0)),
        y in -0.2_f32..-0.05,
        dt in 0.004_f32..0.04,
        steps in 1_u8..40,
    ) {
        let Figure { rig, gait } = neutral().map_err(fail)?;
        let mut walker = Walker::new(&rig, gait, [0.0; 2], 0.0);
        let pose = PlushRigPose { y, ..PlushRigPose::default() };
        let mut step = |towards, feet| {
            let height = walker.step(dt, &Walk { towards, pose: &pose, feet }, &ground);
            (height.place.world.origin[1] + height.pose.y, walker.clone())
        };
        for _ in 0..steps {
            step(glide, Feet::Placed);
        }
        let (lay, asleep) = step(glide, Feet::AsPosed);
        let [left, right] = asleep.feet.map(|foot| foot.lead);
        let is_split = (left - right).abs() > 0.27 && (left > right) == asleep.left_stands();
        prop_assert!(is_split || y > -0.165 && left * right == 0.0, "{left} {right}");
        let (hips, up) = step(None, Feet::Placed);
        prop_assert!((hips - lay).abs() < 5e-4 && up.speed <= 0.0, "{hips} after {lay}");
        for after in 1..60_u8 {
            let (_, walker) = step(None, Feet::Placed);
            let left = up.lag.abs() - LEVEL * dt * f32::from(after);
            prop_assert!((walker.lag.abs() - left.max(0.0)).abs() < 1e-5);
            prop_assert_eq!(walker.feet.map(|foot| foot.xz), asleep.feet.map(|foot| foot.xz));
        }
    }
}
