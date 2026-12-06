use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

mod frame;
mod pose;
mod skeleton;

pub use frame::{Frame, M3, euler, rx, ry, rz};
pub use pose::{PlushRigPose, blend, pose_library};
pub use skeleton::PlushRigSkeleton;

/// Where a lying pose puts the figure.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlushRigLie {
    pub offset: [f32; 3],
    pub roll: f32,
}

/// Named points on a bone, for framing and bounds; `scale` multiplies each point first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlushRigMark {
    pub bone: String,
    pub points: Vec<[f32; 3]>,
    #[serde(default)]
    pub scale: Option<f32>,
    #[serde(default)]
    pub directions: Option<Vec<[f32; 3]>>,
    #[serde(default)]
    pub radii: Option<[f32; 3]>,
}

/// A recipe's rig: the skeleton's rest offsets and its named marks (BODY.md §1).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlushRigSpec {
    pub hips: [f32; 3],
    pub head: [f32; 3],
    pub shoulder: [f32; 3],
    pub upper_arm: f32,
    pub forearm: f32,
    pub arm_root: [f32; 3],
    pub hip_joint: [f32; 3],
    pub knee: [f32; 3],
    pub ankle: [f32; 3],
    pub tail_root: [f32; 3],
    pub tail: [[f32; 4]; 4],
    pub lie: PlushRigLie,
    #[serde(default)]
    pub marks: BTreeMap<String, PlushRigMark>,
    #[serde(default)]
    pub bound: Vec<String>,
}
