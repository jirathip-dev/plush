use super::walk_grounds::{SPOT, to};
use super::{Checked, Figure};
use plushspec::walk::Level;
use plushspec::{GaitPose, PlushGait, PlushRigPose, sample_gait};

fn grid(lo: i8, hi: i8, step: f32) -> Vec<f32> {
    (lo..=hi).map(|n| f32::from(n) * step).collect()
}

fn same(a: f32, b: f32) -> bool {
    (a - b).abs() <= 0.0
}

fn channels(g: &GaitPose) -> [f32; 10] {
    [
        g.foot_l_z,
        g.foot_r_z,
        g.foot_l_y,
        g.foot_r_y,
        g.pelvis_y_offset,
        g.torso_roll,
        g.arm_l_swing,
        g.arm_r_swing,
        g.ear_bounce,
        g.tail_yaw,
    ]
}

#[test]
fn gait_rests_mirrors_and_stays_bounded_on_a_sample() {
    let gait = PlushGait {
        stride_length: 0.25,
        step_height: 0.125,
        hop_bias: 0.375,
        body_bob: 0.0625,
        arm_swing: 0.5,
        ear_bounce: 0.75,
        tail_sway: 0.875,
        pace: 0.62,
    };
    let limits = [
        0.25, 0.25, 0.125, 0.125, 0.0625, 0.085, 0.5, 0.5, 0.75, 0.875,
    ];
    for phase in grid(-64, 64, 0.125) {
        for speed in grid(-2, 10, 0.125) {
            let g = sample_gait(&gait, phase, speed);
            for (c, limit) in channels(&g).into_iter().zip(limits) {
                assert!(c.abs() <= limit + 1e-6, "{phase} {speed}: {g:?}");
                assert!(speed > 0.0 || same(c, 0.0), "{phase} {speed}: {g:?}");
            }
            assert!(same(g.foot_l_z, -g.foot_r_z) && same(g.arm_l_swing, -g.arm_r_swing));
            assert!(g.foot_l_y >= 0.0 && g.foot_r_y >= 0.0);
            assert!(
                same(g.foot_l_y.min(g.foot_r_y), 0.0),
                "{phase} {speed}: {g:?}"
            );
        }
    }
}

#[test]
fn a_walk_on_level_ground_never_lifts_the_figure() -> Checked {
    let figure = Figure::neutral()?;
    for height in [-0.5, 0.0, 0.25] {
        for y in [-0.25, 0.0, 0.25] {
            let pose = PlushRigPose {
                y,
                ..PlushRigPose::default()
            };
            let walk = to(SPOT, &pose);
            let mut walker = figure.walker([0.0, 0.0], 0.0);
            for step in 0..240 {
                let stance = walker.step(1.0 / 60.0, &walk, &Level(height));
                let at = stance.place.world.origin[1];
                assert!(at <= height, "{height} {y} step {step}: {at}");
            }
        }
    }
    Ok(())
}
