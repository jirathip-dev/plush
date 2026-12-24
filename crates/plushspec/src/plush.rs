use crate::body::BodyError;
use crate::body::math::bounding_box;
use crate::body::posed::PosedBody;
use crate::body::resolve::ResolvedBody;
use crate::body::sample::{BodyChannels, BodySample};
use crate::convert;
use crate::error::PlushSpecError;
use crate::rig::{PlushRigPose, PlushRigSkeleton};
use crate::types::{PlushOutfit, PlushSpec};

/// A recipe read, checked and resolved: the handle every host starts from.
#[derive(Debug, Clone, PartialEq)]
pub struct Plush {
    spec: PlushSpec,
    body: ResolvedBody,
}

impl Plush {
    /// Reads a recipe: its version first, an older one converted, then decoded and its body resolved.
    pub fn read(json: &str) -> Result<Self, PlushSpecError> {
        let (tree, _) = convert::plush_tree(json)?;
        Self::from_current(tree)
    }

    pub(crate) fn from_current(tree: serde_json::Value) -> Result<Self, PlushSpecError> {
        Self::of(PlushSpec::from_current(tree)?)
    }

    fn of(spec: PlushSpec) -> Result<Self, PlushSpecError> {
        let body = ResolvedBody::new(&spec.body)?;
        Ok(Self { spec, body })
    }

    /// The same plush wearing `outfit`: its body fragment layered on, its shoe colours and chalk.
    pub fn wearing(&self, outfit: &PlushOutfit) -> Result<Self, PlushSpecError> {
        Self::of(self.spec.wearing(outfit)?)
    }

    /// The recipe: palette, proportions, voice, gait and rig.
    #[must_use]
    pub fn spec(&self) -> &PlushSpec {
        &self.spec
    }

    /// The body with every name expanded, parsed and typed.
    #[must_use]
    pub fn body(&self) -> &ResolvedBody {
        &self.body
    }

    /// The materials in part-id order.
    #[must_use]
    pub fn materials(&self) -> &[String] {
        &self.body.materials
    }

    /// The skeleton in `pose`, the head turned by `look` (yaw, pitch in radians).
    #[must_use]
    pub fn skeleton(&self, pose: &PlushRigPose, look: [f32; 2]) -> PlushRigSkeleton {
        self.spec.rig.skeleton(pose, look[0], look[1])
    }

    /// The box around the skeleton's bound points and the body's extra ones: low, high.
    #[must_use]
    pub fn bounds(&self, skeleton: &PlushRigSkeleton) -> [[f32; 3]; 2] {
        let mut points = skeleton.points();
        points.extend_from_slice(&self.body.bound);
        bounding_box(&points).unwrap_or([[0.0; 3]; 2])
    }

    /// The body in a posed skeleton, to sample at many points.
    #[must_use]
    pub fn posed(&self, skeleton: &PlushRigSkeleton, channels: &BodyChannels) -> PosedBody<'_> {
        self.body.posed(skeleton, &self.spec.palette, channels)
    }

    /// The body at `p` (figure space) in a posed skeleton: distance, winning part and surface.
    pub fn sample(
        &self,
        p: [f32; 3],
        skeleton: &PlushRigSkeleton,
        channels: &BodyChannels,
    ) -> Result<BodySample, BodyError> {
        self.body.sample(p, skeleton, &self.spec.palette, channels)
    }
}
