use super::{assert_close, load_neutral_plush};
use plushspec::{
    GaitPose, Idle, PlushGait, PlushRigPose, blend, cycle, gait_fraction, overlay, pose_library,
    sample_gait, walking_pose,
};
use std::error::Error;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const TOL: f32 = 1e-5;

fn gait() -> PlushGait {
    PlushGait {
        stride_length: 0.5,
        step_height: 0.15,
        hop_bias: 0.0,
        body_bob: 0.1,
        arm_swing: 0.4,
        ear_bounce: 0.03,
        tail_sway: 0.2,
        pace: 1.0,
    }
}

#[test]
fn a_walk_repeats_every_four_strides_and_lifts_each_foot_in_turn() {
    let gait = gait();
    for (distance, want) in [
        (0.0, 0.0),
        (0.5, 0.25),
        (2.0, 0.0),
        (7.5, 0.75),
        (-0.5, 0.75),
    ] {
        assert_close(gait_fraction(&gait, distance), want, TOL, "fraction");
        let step = sample_gait(&gait, want * TAU, 0.8);
        assert_eq!(walking_pose(&gait, distance, 0.8), step);
    }
    let [left, right] = [0.0, 1.0].map(|d| walking_pose(&gait, d, 1.0));
    assert_close(left.foot_l_y, 0.15, TOL, "left");
    assert_close(right.foot_r_y, 0.15, TOL, "right");
}

#[test]
fn a_walk_with_bad_input_stands() {
    let gait = gait();
    let rest = sample_gait(&gait, 0.0, 0.0);
    for bad in [f32::NAN, f32::INFINITY] {
        assert_close(gait_fraction(&gait, bad), 0.0, 0.0, "distance");
        assert_eq!(walking_pose(&gait, 0.0, bad), rest);
    }
    for stride_length in [0.0, -0.5, f32::NAN] {
        let still = PlushGait {
            stride_length,
            ..gait
        };
        assert_close(gait_fraction(&still, 0.3), 0.0, 0.0, "stride");
        assert_close(walking_pose(&still, 0.3, 1.0).foot_l_y, 0.0, 0.0, "stands");
    }
    let endless = PlushGait {
        stride_length: f32::INFINITY,
        ..gait
    };
    assert_close(gait_fraction(&endless, 0.3), 0.0, 0.0, "endless");
}

#[test]
fn idle_breathes_sways_and_blinks_on_its_own_clocks() {
    for (seconds, phase, breath) in [(0.0, 0.25, 1.0), (0.975, 0.5, -1.0), (0.3, 0.0, 0.5)] {
        assert_close(Idle::sample(seconds, phase).breath, breath, TOL, "breath");
    }
    for (seconds, phase, sway) in [(0.0, 0.25, 1.0), (1.375, 0.5, -1.0), (0.425, 0.0, 0.5)] {
        assert_close(Idle::sample(seconds, phase).sway, sway, TOL, "sway");
    }
    for (seconds, phase, blink) in [
        (2.3, 0.0, 1.0),
        (1.125, 0.25, 1.0),
        (2.3525, 0.0, 0.5),
        (2.273_75, 0.0, 0.843_75),
        (2.5, 0.0, 0.0),
        (0.0, 0.0, 0.0),
    ] {
        assert_close(Idle::sample(seconds, phase).blink, blink, TOL, "blink");
    }
    assert_eq!(Idle::sample(1.0, 1.25), Idle::sample(1.0, 0.25));
    assert_eq!(
        Idle::sample(f32::NAN, f32::INFINITY),
        Idle::sample(0.0, 0.0)
    );
}

#[test]
fn an_overlay_adds_the_gait_and_the_idle_life_to_the_pose() -> Result<(), Box<dyn Error>> {
    let base = PlushRigPose {
        y: 0.5,
        roll: 1.0,
        tail: 2.0,
        ..PlushRigPose::default()
    };
    let rest = sample_gait(&load_neutral_plush()?.spec().gait, 0.0, 0.0);
    assert_eq!(overlay(&base, &rest, Idle::default()), base);
    let gait = GaitPose {
        pelvis_y_offset: 0.25,
        torso_roll: PI / 18.0,
        arm_l_swing: PI / 9.0,
        arm_r_swing: -PI / 6.0,
        tail_yaw: FRAC_PI_2,
        ..rest
    };
    let idle = Idle {
        breath: 0.5,
        blink: 1.0,
        sway: 2.0,
    };
    let got = overlay(&base, &gait, idle);
    for (got, want, name) in [
        (got.y, 0.759, "y"),
        (got.roll, 14.6, "roll"),
        (got.arm_l[0], -32.0, "arm_l"),
        (got.arm_r[0], -82.0, "arm_r"),
        (got.tail, 102.0, "tail"),
    ] {
        assert_close(got, want, TOL, name);
    }
    let kept = PlushRigPose {
        y: base.y,
        roll: base.roll,
        arm_l: base.arm_l,
        arm_r: base.arm_r,
        tail: base.tail,
        ..got
    };
    assert_eq!(kept, base);
    Ok(())
}

#[test]
fn a_cycle_swings_and_bobs_about_its_mid_pose() -> Result<(), Box<dyn Error>> {
    let library = pose_library(
        r#"{ "hop": { "y": 0.5, "lean": 4, "tail": 1, "eyes": "wide" },
             "hop.swing": { "y": 0.75, "lean": 10, "tail": 1, "eyes": "shut" },
             "hop.bob": { "y": 0.5, "lean": 4, "tail": 9 },
             "held": { "lean": 3 } }"#,
    )?;
    let at = |phase| cycle(&library, "hop", phase).ok_or("hop");
    for (phase, y, lean, tail) in [
        (0.0, 0.5, 4.0, 9.0),
        (FRAC_PI_2, 0.75, 10.0, 1.0),
        (PI, 0.5, 4.0, -7.0),
        (-FRAC_PI_2, 0.75, -2.0, 1.0),
        (PI / 6.0, 0.625, 7.0, 7.928_203),
    ] {
        let pose = at(phase)?;
        assert_close(pose.y, y, TOL, "y bounces on both halves");
        assert_close(pose.lean, lean, TOL, "lean");
        assert_close(pose.tail, tail, TOL, "tail");
        assert_eq!(pose.eyes, "wide");
    }
    assert_eq!(at(f32::NAN)?, at(0.0)?);
    assert_eq!(cycle(&library, "held", 1.0).as_ref(), library.get("held"));
    assert_eq!(cycle(&library, "none", 1.0), None);
    Ok(())
}

#[test]
fn a_blend_takes_every_flag_and_label_of_the_nearer_pose() -> Result<(), Box<dyn Error>> {
    let library = pose_library(
        r#"{ "a": { "label": "A" },
             "b": { "label": "B", "eyes": "shut", "tongue": true, "mouth": true, "chalky": true, "lie": true } }"#,
    )?;
    let (a, b) = (library.get("a").ok_or("a")?, library.get("b").ok_or("b")?);
    assert_eq!((&blend(a, b, 0.49), &blend(a, b, 0.5)), (a, b));
    Ok(())
}
