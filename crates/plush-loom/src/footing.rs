use plushspec::walk::{Feet, Ground, GroundPoint, Stance, Walk, Walker};
use plushspec::{PlushGait, PlushRigPose, PlushRigSpec};

use crate::{Activity, Expression, PoseBlender, activity_pose};

const UP: f32 = 0.02;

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

/// Grounded feet and smooth activity and expression blends. A toy that wakes gets up, and only then turns and walks.
#[derive(Clone, Debug, PartialEq)]
pub struct FootedWalker {
    walker: Walker,
    blender: PoseBlender,
    phase: f32,
    is_low: bool,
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
            is_low: false,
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
        let asleep = matches!(activity, Activity::Sleep);
        let is_under = (blended.y + UP - target_pose.y).is_sign_negative();
        self.is_low = asleep || self.is_low && is_under;
        let waits = self.is_low && !asleep && towards.is_some();
        let mut stance = self.walker.step(
            dt,
            &Walk {
                towards: towards.filter(|_| !waits),
                pose: &blended,
                feet: if asleep { Feet::AsPosed } else { Feet::Placed },
            },
            ground,
        );
        stance.arrived &= !waits;
        stance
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
