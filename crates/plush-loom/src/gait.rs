/// Drive the two alternating steps of a gait cycle from path distance in rig units.
#[must_use]
pub fn walking_pose(
    gait: &plushspec::PlushGait,
    distance: f32,
    weight: f32,
) -> plushspec::GaitPose {
    let cycle = 4.0 * gait.stride_length;
    let phase = if cycle.is_finite() && cycle > 0.0 && distance.is_finite() {
        distance.rem_euclid(cycle) / cycle * std::f32::consts::TAU
    } else {
        0.0
    };
    plushspec::sample_gait(
        gait,
        phase,
        if weight.is_finite() && cycle > 0.0 {
            weight
        } else {
            0.0
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gait() -> plushspec::PlushGait {
        plushspec::PlushGait {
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
    fn opposite_steps_and_stationary_feet() {
        let gait = gait();
        let a = walking_pose(&gait, 0., 1.);
        let b = walking_pose(&gait, 1., 1.);
        assert!(a.foot_l_y > 0. && b.foot_r_y > 0.);
        assert_eq!(a, walking_pose(&gait, 2., 1.));
        let still = walking_pose(&gait, 1., 0.);
        assert!(still.foot_l_y.abs() + still.foot_r_y.abs() < f32::EPSILON);
    }

    fn close(a: plushspec::GaitPose, b: plushspec::GaitPose) -> bool {
        let all = |p: plushspec::GaitPose| {
            [
                p.foot_l_z,
                p.foot_r_z,
                p.foot_l_y,
                p.foot_r_y,
                p.pelvis_y_offset,
                p.torso_roll,
                p.arm_l_swing,
                p.arm_r_swing,
                p.ear_bounce,
                p.tail_yaw,
            ]
        };
        all(a).iter().zip(all(b)).all(|(x, y)| (x - y).abs() < 1e-4)
    }

    #[test]
    fn the_cycle_repeats_every_four_strides_and_guards_bad_input() {
        let gait = gait();
        let cycle = 4.0 * gait.stride_length;
        for d in [0.1_f32, 0.35, 0.8, 1.7] {
            assert!(close(
                walking_pose(&gait, d, 1.),
                walking_pose(&gait, d + 3. * cycle, 1.)
            ));
        }
        let back = walking_pose(&gait, -0.4, 1.);
        assert!(close(back, walking_pose(&gait, cycle - 0.4, 1.)));
        let still = plushspec::PlushGait {
            stride_length: 0.,
            ..gait
        };
        let zero = plushspec::sample_gait(&still, 0., 0.);
        assert_eq!(walking_pose(&still, 1., 1.), zero);
        assert_eq!(
            walking_pose(&gait, f32::NAN, f32::NAN),
            plushspec::sample_gait(&gait, 0., 0.)
        );
    }
}
