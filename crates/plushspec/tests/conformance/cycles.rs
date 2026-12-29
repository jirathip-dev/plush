use proptest::num::f32::{NEGATIVE, NORMAL, POSITIVE, SUBNORMAL, ZERO};
use proptest::prelude::*;
use proptest::test_runner::{FileFailurePersistence, RngSeed};

pub(super) fn config() -> ProptestConfig {
    ProptestConfig {
        failure_persistence: Some(Box::new(FileFailurePersistence::WithSource(
            "proptest-regressions",
        ))),
        rng_seed: RngSeed::Fixed(165),
        ..ProptestConfig::default()
    }
}

pub(super) fn finite() -> impl Strategy<Value = f32> {
    let any = POSITIVE | NEGATIVE | NORMAL | SUBNORMAL | ZERO;
    let behind = (-45.0_f32..0.0).prop_map(|power| -10.0_f32.powf(power));
    prop_oneof![any, behind, -100.0_f32..100.0]
}
