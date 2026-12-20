use plushspec::{GaitPose, PlushRigPose, blend};

use crate::Idle;

/// Smoothly blends between rig poses across activity transitions without snapping.
#[derive(Clone, Debug, PartialEq)]
pub struct PoseBlender {
    current: PlushRigPose,
    rate: f32,
}

impl PoseBlender {
    /// Creates a blender starting at `initial` with exponential smoothing `rate` (1/s).
    #[must_use]
    pub fn new(initial: PlushRigPose, rate: f32) -> Self {
        Self {
            current: initial,
            rate: if rate.is_finite() && rate > 0.0 {
                rate
            } else {
                8.0
            },
        }
    }

    /// Advances the blended pose toward `target` over `dt` seconds.
    pub fn step(&mut self, target: &PlushRigPose, dt: f32) -> &PlushRigPose {
        let dt = if dt.is_finite() && dt > 0.0 { dt } else { 0.0 };
        let alpha = (1.0 - (-self.rate * dt).exp()).clamp(0.0, 1.0);
        self.current = blend(&self.current, target, alpha);
        self.current.eyes.clone_from(&target.eyes);
        self.current.mouth = target.mouth;
        self.current.tongue = target.tongue;
        &self.current
    }

    /// Current blended pose.
    #[must_use]
    pub const fn pose(&self) -> &PlushRigPose {
        &self.current
    }
}

/// Overlays subtle breathing, sway and gait swing onto a base rig pose.
#[must_use]
pub fn compose_pose(base: &PlushRigPose, gait: &GaitPose, idle: Idle) -> PlushRigPose {
    let mut pose = base.clone();
    pose.y += gait.pelvis_y_offset + idle.breath * 0.018;
    pose.roll += gait.torso_roll.to_degrees() + idle.sway * 1.8;
    pose.arm_l[0] += gait.arm_l_swing.to_degrees();
    pose.arm_r[0] += gait.arm_r_swing.to_degrees();
    pose.tail += gait.tail_yaw.to_degrees() + idle.sway * 5.0;
    pose
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Activity, Expression, activity_pose};

    #[test]
    fn blender_converges_smoothly_without_overshoot() {
        let start = activity_pose(Activity::Idle, Expression::Neutral, 0.0);
        let goal = activity_pose(Activity::Carry, Expression::Focused, 0.0);
        let mut blender = PoseBlender::new(start.clone(), 10.0);
        let mid = blender.step(&goal, 0.08).clone();
        assert!(mid.arm_l[0] < start.arm_l[0] && mid.arm_l[0] > goal.arm_l[0]);
        for _ in 0..40 {
            let _ = blender.step(&goal, 0.05);
        }
        assert!((blender.pose().arm_l[0] - goal.arm_l[0]).abs() < 0.25);
        assert_eq!(blender.pose().eyes, "narrow");
    }
}
