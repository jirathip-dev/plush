use loom_render::Vec3;
use proptest::num::f32::{NEGATIVE, NORMAL, POSITIVE, SUBNORMAL, ZERO};
use proptest::prelude::*;
use proptest::test_runner::{FileFailurePersistence, RngSeed};

pub(crate) fn config() -> ProptestConfig {
    ProptestConfig {
        failure_persistence: Some(Box::new(FileFailurePersistence::WithSource(
            "proptest-regressions",
        ))),
        rng_seed: RngSeed::Fixed(142),
        ..ProptestConfig::default()
    }
}

pub(crate) fn vec3(span: f32) -> impl Strategy<Value = Vec3> {
    prop::array::uniform3(-span..span).prop_map(Vec3::from)
}

pub(crate) fn way() -> impl Strategy<Value = Vec3> {
    vec3(1.0).prop_filter_map("a way", |way| {
        (way.length() > 0.05).then(|| way.normalize())
    })
}

pub(crate) fn number() -> impl Strategy<Value = f32> {
    let any = POSITIVE | NEGATIVE | NORMAL | SUBNORMAL | ZERO;
    let behind = (-45.0_f32..0.0).prop_map(|power| -10.0_f32.powf(power));
    prop_oneof![any, behind, -100.0_f32..100.0]
}
