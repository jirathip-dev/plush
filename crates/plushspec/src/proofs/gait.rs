use crate::gait::sample_gait;
use crate::types::PlushGait;

use super::{any_finite, any_pos_small, any_small_coord};

fn any_param() -> f32 {
    any_pos_small(0, 8, 0.125)
}

fn any_gait() -> PlushGait {
    PlushGait {
        stride_length: any_param(),
        step_height: any_param(),
        hop_bias: any_param(),
        body_bob: any_param(),
        arm_swing: any_param(),
        ear_bounce: any_param(),
        tail_sway: any_param(),
        pace: 0.62,
    }
}

#[kani::proof]
#[kani::unwind(2)]
fn gait_rests_at_speed_zero() {
    let g = sample_gait(&any_gait(), any_finite(-1e6, 1e6), any_finite(-1e6, 0.0));
    assert!(
        g.foot_l_z == 0.0
            && g.foot_r_z == 0.0
            && g.foot_l_y == 0.0
            && g.foot_r_y == 0.0
            && g.pelvis_y_offset == 0.0
            && g.torso_roll == 0.0
            && g.arm_l_swing == 0.0
            && g.arm_r_swing == 0.0
            && g.ear_bounce == 0.0
            && g.tail_yaw == 0.0
    );
}

#[kani::proof]
#[kani::unwind(2)]
#[kani::solver(kissat)]
fn gait_mirrors_and_stays_bounded() {
    let gait = any_gait();
    let speed = any_small_coord(-4, 12, 0.125);
    let g = sample_gait(&gait, any_finite(-1e6, 1e6), speed);
    let mirrored = g.foot_l_z == -g.foot_r_z && g.arm_l_swing == -g.arm_r_swing;
    let one_foot_up = g.foot_l_y >= 0.0 && g.foot_r_y >= 0.0 && g.foot_l_y.min(g.foot_r_y) == 0.0;
    let feet =
        g.foot_l_z.abs() <= gait.stride_length && g.foot_l_y.max(g.foot_r_y) <= gait.step_height;
    let swing = g.torso_roll.abs() <= 0.085
        && g.arm_l_swing.abs() <= gait.arm_swing
        && g.ear_bounce.abs() <= gait.ear_bounce
        && g.tail_yaw.abs() <= gait.tail_sway;
    assert!(mirrored && one_foot_up && feet && swing);
}

#[kani::proof]
#[kani::unwind(2)]
#[kani::solver(kissat)]
fn gait_pelvis_stays_in_its_bob() {
    let gait = any_gait();
    let speed = any_small_coord(-4, 12, 0.125);
    let g = sample_gait(&gait, any_finite(-1e6, 1e6), speed);
    assert!(g.pelvis_y_offset >= 0.0 && g.pelvis_y_offset <= gait.body_bob + 1e-6);
}
