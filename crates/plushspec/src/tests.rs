#[path = "../tests/conformance/cycles.rs"]
pub(crate) mod cycles;

use crate::rig::{PlushRigPose, PlushRigSpec};
use crate::types::PlushGait;
use proptest::prelude::*;
use serde::Deserialize;

const NEUTRAL: &str = include_str!("../../../spec/fixtures/neutral-figure.json");

#[derive(Deserialize)]
pub(crate) struct Figure {
    pub(crate) gait: PlushGait,
    pub(crate) rig: PlushRigSpec,
}

pub(crate) fn neutral() -> serde_json::Result<Figure> {
    serde_json::from_str(NEUTRAL)
}

pub(crate) fn fail(e: impl std::fmt::Display) -> TestCaseError {
    TestCaseError::fail(e.to_string())
}

pub(crate) fn vec3(span: f32) -> impl Strategy<Value = [f32; 3]> {
    prop::array::uniform3(-span..span)
}

pub(crate) fn pose() -> impl Strategy<Value = PlushRigPose> {
    let numbers = prop::collection::vec(-180.0_f32..180.0, 24);
    (numbers, -0.3_f32..0.3).prop_map(|(numbers, y)| {
        let mut pose = PlushRigPose::default();
        for (own, number) in pose.numbers_mut().into_iter().zip(numbers) {
            *own = number;
        }
        PlushRigPose { y, ..pose }
    })
}
