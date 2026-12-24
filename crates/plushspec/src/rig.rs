use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

mod frame;
mod overlay;
mod pose;
mod skeleton;

pub(crate) use frame::mat_vec;
pub use frame::{Frame, M3, euler, rx, ry, rz};
pub use overlay::{Idle, overlay};
pub use pose::{PlushRigPose, blend, cycle, pose_library};
pub use skeleton::PlushRigSkeleton;

/// Where the figure stands in the world: the host's, or the walker's.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    pub world: Frame,
    pub squash: f32,
}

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
    pub scale: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub directions: Option<Vec<[f32; 3]>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radii: Option<[f32; 3]>,
}

/// A recipe's rig: the skeleton's rest offsets and its named marks (BODY.md §1).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlushRigSpec {
    pub hips: [f32; 3],
    pub head: [f32; 3],
    pub shoulder: [f32; 3],
    pub arm_root: [f32; 3],
    pub hip_joint: [f32; 3],
    pub knee: [f32; 3],
    pub ankle: [f32; 3],
    pub tail_root: [f32; 3],
    pub upper_arm: f32,
    pub forearm: f32,
    pub tail: [[f32; 4]; 4],
    pub lie: PlushRigLie,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub marks: BTreeMap<String, PlushRigMark>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bound: Vec<String>,
}
