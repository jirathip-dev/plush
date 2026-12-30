use serde::{Deserialize, Serialize};

pub use crate::error::PlushSpecError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PlushMood {
    Cozy,
    Happy,
    Curious,
    Sleepy,
    Surprised,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PlushGait {
    pub stride_length: f32,
    pub step_height: f32,
    pub hop_bias: f32,
    pub body_bob: f32,
    pub arm_swing: f32,
    pub ear_bounce: f32,
    pub tail_sway: f32,
    pub pace: f32,
}
