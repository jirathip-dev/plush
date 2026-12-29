use crate::body::math::UNDER_ONE;
use crate::types::PlushGait;
use std::f32::consts::TAU;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GaitPose {
    pub foot_l_z: f32,
    pub foot_r_z: f32,
    pub foot_l_y: f32,
    pub foot_r_y: f32,
    pub pelvis_y_offset: f32,
    pub torso_roll: f32,
    pub arm_l_swing: f32,
    pub arm_r_swing: f32,
    pub ear_bounce: f32,
    pub tail_yaw: f32,
}

#[must_use]
pub fn sample_gait(gait: &PlushGait, phase: f32, speed: f32) -> GaitPose {
    let speed = speed.clamp(0.0, 1.0);
    let (sin, cos) = (phase.sin(), phase.cos());
    let (hop, foot_l_z) = (sin.abs(), gait.stride_length * sin * speed);
    let bob =
        gait.body_bob * (1.0 - gait.hop_bias) * hop + gait.body_bob * gait.hop_bias * hop * hop;
    GaitPose {
        foot_l_z,
        foot_r_z: -foot_l_z,
        foot_l_y: gait.step_height * cos.max(0.0) * speed,
        foot_r_y: gait.step_height * (-cos).max(0.0) * speed,
        pelvis_y_offset: bob * speed,
        torso_roll: 0.085 * sin * speed,
        arm_l_swing: -gait.arm_swing * sin * speed,
        arm_r_swing: gait.arm_swing * sin * speed,
        ear_bounce: gait.ear_bounce * (phase * 2.0 - 0.45).sin() * speed,
        tail_yaw: gait.tail_sway * cos * speed,
    }
}

/// Where `distance` falls in a cycle this long, in [0, 1): just behind the start is the end; invalid input is 0.
#[must_use]
pub fn cycle_fraction(distance: f32, cycle: f32) -> f32 {
    if cycle.is_finite() && cycle > 0.0 && distance.is_finite() {
        (distance.rem_euclid(cycle) / cycle).min(UNDER_ONE)
    } else {
        0.0
    }
}

/// Where path distance `distance` falls in the four-stride cycle of a walk, in [0, 1); invalid input is 0.
#[must_use]
pub fn gait_fraction(gait: &PlushGait, distance: f32) -> f32 {
    cycle_fraction(distance, 4.0 * gait.stride_length)
}

/// The gait after path `distance` in rig units; an invalid `weight` or a gait with no stride stands.
#[must_use]
pub fn walking_pose(gait: &PlushGait, distance: f32, weight: f32) -> GaitPose {
    let walks = weight.is_finite() && gait.stride_length > 0.0;
    let phase = gait_fraction(gait, distance) * TAU;
    sample_gait(gait, phase, if walks { weight } else { 0.0 })
}
