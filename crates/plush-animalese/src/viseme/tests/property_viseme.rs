use proptest::prelude::*;

use crate::tests::cycles::{config, finite};
use crate::{Viseme, viseme_of};

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_mouth_keeps_to_its_range_and_opens_with_loudness(
        samples in prop::collection::vec(-1.0_f32..1.0, 0..600),
        rate in prop_oneof![8000.0_f32..48000.0, finite()],
        quiet in 0.0_f32..1.0,
    ) {
        let heard = |by: f32| viseme_of(&samples.iter().map(|x| x * by).collect::<Vec<_>>(), rate);
        let mouth = heard(1.0);
        prop_assert!((0.0..=1.0).contains(&mouth.open) && (0.0..=1.0).contains(&mouth.round));
        prop_assert!((-0.3..=1.0).contains(&mouth.smile));
        prop_assert!(heard(quiet).open <= mouth.open + 1e-4);
        prop_assert_eq!(heard(-1.0), mouth);
        prop_assert_eq!(heard(0.0), Viseme::default());
    }

    #[test]
    fn a_hum_rounds_the_mouth_and_a_hiss_widens_it(
        low in 80.0_f32..250.0,
        high in 3500.0_f32..7000.0,
        loud in 0.1_f32..1.0,
    ) {
        let [hum, hiss] = [low, high].map(|hz| {
            let turn = std::f32::consts::TAU * hz / 24_000.0;
            let wave: Vec<f32> = (0_u16..480).map(|n| loud * (turn * f32::from(n)).sin()).collect();
            viseme_of(&wave, 24_000.0)
        });
        prop_assert!(hum.round > 0.9 && hiss.round < 0.2, "{hum:?} {hiss:?}");
        prop_assert!(hum.smile < 0.0 && hiss.smile > 0.5, "{hum:?} {hiss:?}");
    }
}
