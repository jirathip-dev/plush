use super::any::{config, vec3};
use super::*;
use proptest::prelude::*;

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_whole_number_is_the_greatest_count_not_over_the_value(
        value in prop_oneof![-10.0_f32..70_000.0, any::<f32>()],
        most in prop_oneof![0_usize..70_000, any::<usize>()],
    ) {
        let own = whole(value, most);
        let top = most.min(65_535);
        prop_assert!(own <= top);
        prop_assert!(own == 0 || float(own) <= value);
        prop_assert!(own == top || value.is_nan() || float(own + 1) > value);
    }

    #[test]
    fn a_cell_is_the_floor_and_never_leaves_its_range(
        near in -30_000.0_f32..30_000.0,
        wild in any::<f32>(),
    ) {
        let own = cell(near);
        let off = f64::from(near) - f64::from(own);
        prop_assert!((0.0..1.0).contains(&off), "{own} for {near}");
        prop_assert!((-30_001..=30_000).contains(&cell(wild)));
    }

    #[test]
    fn a_step_is_a_share_that_never_turns_back(
        ends in (-100.0_f32..100.0, 0.001_f32..100.0),
        at in prop::array::uniform2(-300.0_f32..300.0),
    ) {
        let (from, to) = (ends.0, ends.0 + ends.1);
        let [low, high] = [at[0].min(at[1]), at[0].max(at[1])];
        let [first, last] = [low, high].map(|x| step(from, to, x));
        prop_assert!((0.0..=1.0).contains(&first) && (0.0..=1.0).contains(&last));
        prop_assert!(first <= last + 1e-6, "{first} then {last}");
        prop_assert!((step(to, from, low) - (1.0 - first)).abs() < 1e-5);
        prop_assert!(step(from, to, from) <= 0.0 && step(from, to, to) >= 1.0);
    }

    #[test]
    fn chance_and_noise_are_shares_and_noise_never_jumps(
        on in prop::array::uniform3(any::<i32>()),
        p in vec3(100.0),
        off in vec3(0.03),
    ) {
        prop_assert!((0.0..1.0).contains(&chance(on[0], on[1], on[2])));
        let (here, there) = (noise(p), noise(p + off));
        prop_assert!((0.0..=1.0).contains(&here), "{here}");
        let most = 1.5 * off.abs().element_sum() + 1e-4;
        prop_assert!((here - there).abs() <= most, "{here} then {there}");
    }

    #[test]
    fn what_a_host_hands_over_is_always_made_a_number(
        value in any::<f32>(),
        at in prop::array::uniform3(any::<f32>()),
    ) {
        prop_assert!(finite(value, 0.5).is_finite());
        prop_assert!(place(Vec3::from(at)).is_finite());
        prop_assert!(!value.is_finite() || finite(value, 0.5).to_bits() == value.to_bits());
    }
}
