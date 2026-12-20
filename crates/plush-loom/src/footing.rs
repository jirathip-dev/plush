use plushspec::walk::{Feet, Ground, GroundPoint, Stance, Walk, Walker};
use plushspec::{Plush, PlushRigPose};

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
    /// Places a new grounded walker at world XZ `at` facing `heading` radians about +Y.
    #[must_use]
    pub fn new(plush: &Plush, at: [f32; 2], heading: f32) -> Self {
        let initial = activity_pose(Activity::Idle, Expression::Neutral, 0.0);
        Self {
            walker: Walker::new(plush, at, heading),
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
        let dt = if dt.is_finite() && dt > 0.0 { dt } else { 0.0 };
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
    use super::*;

    #[test]
    fn footed_walker_plants_feet_on_sloped_surface() {
        let json = include_str!("../../../spec/fixtures/neutral-plush.plush.json");
        let Ok(plush) = Plush::read(json) else {
            return;
        };
        let mut walker = FootedWalker::new(&plush, [0.0, 0.0], 0.0);
        let slope = SurfaceQuery::new(|x, z| (0.2 * z + 0.05 * x, [0.05, 0.2]));
        let mut stance = walker.step(
            0.05,
            Some([0.0, 2.0]),
            Activity::Walk,
            Expression::Focused,
            &slope,
        );
        for _ in 0..30 {
            stance = walker.step(
                0.05,
                Some([0.0, 2.0]),
                Activity::Walk,
                Expression::Focused,
                &slope,
            );
        }
        assert!(stance.place.world.origin[1] > 0.05);
        assert!(stance.pose.ankle_l.abs() > 1.0);
        assert_eq!(stance.pose.eyes, "narrow");
    }
}
