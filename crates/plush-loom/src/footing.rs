use plushspec::walk::{Feet, Ground, GroundPoint, Stance, Walk, Walker};
use plushspec::{PlushGait, PlushRigPose, PlushRigSpec};

use crate::{Activity, Expression, PoseBlender, activity_pose};

/// Bridges any height and slope callback to `plushspec::walk::Ground`.
pub struct SurfaceQuery<F> {
    sample: F,
}

impl<F> SurfaceQuery<F>
where
    F: Fn(f32, f32) -> (f32, [f32; 2]),
{
    #[must_use]
    pub const fn new(sample: F) -> Self {
        Self { sample }
    }
}

impl<F> Ground for SurfaceQuery<F>
where
    F: Fn(f32, f32) -> (f32, [f32; 2]),
{
    fn at(&self, x: f32, z: f32) -> GroundPoint {
        let (height, slope) = (self.sample)(x, z);
        GroundPoint {
            height: if height.is_finite() { height } else { 0.0 },
            slope: slope.map(|v| if v.is_finite() { v } else { 0.0 }),
        }
    }
}

/// Combines grounded IK foot placement with smooth activity and expression blending.
#[derive(Clone, Debug, PartialEq)]
pub struct FootedWalker {
    walker: Walker,
    blender: PoseBlender,
    phase: f32,
}

impl FootedWalker {
    /// Places a new grounded walker with this rig and gait at world XZ `at` facing `heading` radians about +Y.
    #[must_use]
    pub fn new(rig: &PlushRigSpec, gait: PlushGait, at: [f32; 2], heading: f32) -> Self {
        let initial = activity_pose(Activity::Idle, Expression::Neutral, 0.0);
        Self {
            walker: Walker::new(rig, gait, at, heading),
            blender: PoseBlender::new(initial, 9.0),
            phase: 0.0,
        }
    }

    /// Advances foot placement and pose blending over `dt` seconds against `ground`.
    pub fn step(
        &mut self,
        dt: f32,
        towards: Option<[f32; 2]>,
        activity: Activity,
        expression: Expression,
        ground: &dyn Ground,
    ) -> Stance {
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        self.phase = (self.phase + dt * 5.2).rem_euclid(std::f32::consts::TAU);
        let target_pose = activity_pose(activity, expression, self.phase);
        let blended = self.blender.step(&target_pose, dt).clone();
        let feet = if matches!(activity, Activity::Sleep) {
            Feet::AsPosed
        } else {
            Feet::Placed
        };
        self.walker.step(
            dt,
            &Walk {
                towards,
                pose: &blended,
                feet,
            },
            ground,
        )
    }

    /// Current blended pose before leg placement.
    #[must_use]
    pub const fn pose(&self) -> &PlushRigPose {
        self.blender.pose()
    }
}

#[cfg(test)]
mod tests {
    #[cfg(not(target_family = "wasm"))]
    mod property_footing;
}
