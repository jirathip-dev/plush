mod error;
pub mod gait;
mod math;
mod motion;
#[cfg(kani)]
mod proofs;
pub mod rig;
#[cfg(test)]
mod tests;
pub mod types;
pub mod walk;

pub use error::MOTION_SCHEMA_VERSION;
pub use gait::{GaitPose, cycle_fraction, gait_fraction, sample_gait, walking_pose};
pub use motion::{SoftField, SoftFrame, SoftLate, SoftMark, SoftMotion, SoftPlace};
pub use rig::{
    Frame, Idle, Placement, PlushRigPose, PlushRigSkeleton, PlushRigSpec, blend, cycle, overlay,
    pose_library,
};
pub use types::{PlushGait, PlushMood, PlushSpecError};
