use super::PlushRigPose;
use crate::gait::GaitPose;

/// Normalized motion channels for a resting figure; the default is still.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Idle {
    pub breath: f32,
    pub blink: f32,
    pub sway: f32,
}

impl Idle {
    /// Sample at elapsed seconds with a stable per-figure phase in turns.
    #[must_use]
    pub fn sample(seconds: f32, phase: f32) -> Self {
        let safe = |x: f32| if x.is_finite() { x } else { 0.0 };
        let offset = safe(phase).rem_euclid(1.0);
        let time = safe(seconds);
        let wave = |period: f32| {
            ((time.rem_euclid(period) / period + offset) * std::f32::consts::TAU).sin()
        };
        let cycle = (time.rem_euclid(4.7) + offset * 4.7).rem_euclid(4.7);
        let close = (1.0 - (cycle - 2.3).abs() / 0.105).max(0.0);
        Self {
            breath: wave(3.6 + 0.6 * offset),
            blink: close * close * (3.0 - 2.0 * close),
            sway: wave(5.1 + 0.8 * offset),
        }
    }
}

/// Lays a gait's bob and swing and a resting figure's breath and sway over `base` (BODY.md §2).
#[must_use]
pub fn overlay(base: &PlushRigPose, gait: &GaitPose, idle: Idle) -> PlushRigPose {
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

    mod property_overlay;
}
