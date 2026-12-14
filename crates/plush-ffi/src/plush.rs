use crate::error::PlushError;
use crate::info::{Gait, GaitPose, PlushInfo};
use crate::pose::Pose;
use crate::records::{Channels, Placement, Sample, Skeleton, Vec2, Vec3};
use plushspec::{BodyChannels, PlushOutfit, PlushRigPose, PlushRigSkeleton, convert};
use std::collections::HashMap;
use std::sync::Arc;

/// A recipe read, checked and resolved: the handle every host starts from.
#[derive(Debug, uniffi::Object)]
pub struct Plush(pub(crate) plushspec::Plush);

/// A shader text: its WGSL, the same as Metal source, and the materials its part numbers name.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Shader {
    pub wgsl: String,
    pub msl: String,
    pub materials: Vec<String>,
}

impl Plush {
    fn posed(&self, pose: Pose, look: Vec2) -> PlushRigSkeleton {
        self.0.skeleton(&PlushRigPose::from(pose), look.into())
    }
}

#[uniffi::export]
impl Plush {
    /// Reads a recipe: its version first, an older one converted, then decoded and its body resolved.
    #[uniffi::constructor]
    pub fn new(json: &str) -> Result<Arc<Self>, PlushError> {
        Ok(Arc::new(Self(plushspec::Plush::read(json)?)))
    }

    /// The same plush wearing an outfit, read the same way.
    pub fn wearing(&self, outfit_json: &str) -> Result<Arc<Self>, PlushError> {
        let outfit = PlushOutfit::from_json_str(outfit_json)?;
        Ok(Arc::new(Self(self.0.wearing(&outfit)?)))
    }

    /// The recipe's names, palette, proportions, gait, voice, materials and rig marks.
    #[must_use]
    pub fn info(&self) -> PlushInfo {
        PlushInfo::of(&self.0)
    }

    /// The skeleton in `pose`, the head turned by `look` (yaw, pitch in radians), and the box around it.
    #[must_use]
    pub fn skeleton(&self, pose: Pose, look: Vec2) -> Skeleton {
        let skeleton = self.posed(pose, look);
        Skeleton::of(&skeleton, self.0.bounds(&skeleton))
    }

    /// The body at `at` (figure space) in `pose`, the head turned by `look`.
    pub fn sample(
        &self,
        at: Vec3,
        pose: Pose,
        look: Vec2,
        channels: Channels,
    ) -> Result<Sample, PlushError> {
        let skeleton = self.posed(pose, look);
        let hit = self
            .0
            .sample(at.into(), &skeleton, &BodyChannels::from(channels))?;
        Ok(hit.into())
    }

    /// The body as WGSL and as Metal source, with its materials in part order.
    pub fn shader(&self) -> Result<Shader, PlushError> {
        let shader = plush_wgsl::shader(&self.0);
        Ok(Shader {
            msl: plush_msl::metal(&shader.wgsl)?,
            wgsl: shader.wgsl,
            materials: shader.materials,
        })
    }

    /// The bytes of the shader's `PlushRig` for `pose`, the head turned by `look`, with its channels, where it stands.
    #[must_use]
    pub fn rig(&self, pose: Pose, look: Vec2, channels: Channels, place: Placement) -> Vec<u8> {
        let skeleton = self.posed(pose, look);
        let channels = BodyChannels::from(channels);
        let place = plushspec::Placement::from(place);
        plush_wgsl::rig_bytes(&self.0, &skeleton, &channels, &place).to_vec()
    }
}

/// The stand pose a missing pose field keeps.
#[uniffi::export]
#[must_use]
pub fn stand_pose() -> Pose {
    PlushRigPose::default().into()
}

/// The channels a host starts from: every float 0 but the scales and blush size, which are 1.
#[uniffi::export]
#[must_use]
pub fn default_channels() -> Channels {
    BodyChannels::default().into()
}

/// Decodes a pose library: JSON `{ "name": pose }` (BODY.md §2).
#[uniffi::export]
pub fn pose_library(json: &str) -> Result<HashMap<String, Pose>, PlushError> {
    let library = plushspec::pose_library(json)?;
    Ok(library
        .into_iter()
        .map(|(name, pose)| (name, pose.into()))
        .collect())
}

/// Blends `a` toward `b` by `t` (BODY.md §2).
#[uniffi::export]
#[must_use]
pub fn blend(a: Pose, b: Pose, t: f32) -> Pose {
    plushspec::blend(&a.into(), &b.into(), t).into()
}

/// The gait at `phase` radians and `speed` 0 to 1 (MATH.md §5).
#[uniffi::export]
#[must_use]
pub fn gait_pose(gait: Gait, phase: f32, speed: f32) -> GaitPose {
    let g = plushspec::sample_gait(&gait.into(), phase, speed);
    GaitPose {
        foot_l_z: g.foot_l_z,
        foot_r_z: g.foot_r_z,
        foot_l_y: g.foot_l_y,
        foot_r_y: g.foot_r_y,
        pelvis_y_offset: g.pelvis_y_offset,
        torso_roll: g.torso_roll,
        arm_l_swing: g.arm_l_swing,
        arm_r_swing: g.arm_r_swing,
        ear_bounce: g.ear_bounce,
        tail_yaw: g.tail_yaw,
    }
}

/// A plush file of any version from the oldest converted up, as the current version.
#[uniffi::export]
pub fn convert_plush(json: &str) -> Result<String, PlushError> {
    Ok(convert::plush(json)?.json)
}

/// An outfit file of any version from the oldest converted up, as the current version.
#[uniffi::export]
pub fn convert_outfit(json: &str) -> Result<String, PlushError> {
    Ok(convert::outfit(json)?.json)
}
