/// Normalized motion channels for a resting figure.
#[derive(Clone, Copy, Debug, PartialEq)]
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deterministic_channels_are_bounded() {
        for i in 0..800_i16 {
            let t = f32::from(i) * 0.01;
            let idle = Idle::sample(t, 0.2);
            assert_eq!(idle, Idle::sample(t, 0.2));
            assert!(
                idle.breath.abs() <= 1.0
                    && idle.sway.abs() <= 1.0
                    && (0.0..=1.0).contains(&idle.blink)
            );
        }
        assert!(Idle::sample(2.3, 0.0).blink > 0.99);
        assert_ne!(Idle::sample(1.0, 0.0), Idle::sample(1.0, 0.5));
        assert_eq!(
            Idle::sample(f32::NAN, f32::INFINITY),
            Idle::sample(0.0, 0.0)
        );
    }
}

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
mod gait_tests {
    use super::*;
    #[test]
    fn opposite_steps_and_stationary_feet() {
        let gait = plushspec::PlushGait {
            stride_length: 0.5,
            step_height: 0.15,
            hop_bias: 0.0,
            body_bob: 0.1,
            arm_swing: 0.4,
            ear_bounce: 0.03,
            tail_sway: 0.2,
            pace: 1.0,
        };
        let a = walking_pose(&gait, 0., 1.);
        let b = walking_pose(&gait, 1., 1.);
        assert!(a.foot_l_y > 0. && b.foot_r_y > 0.);
        assert_eq!(a, walking_pose(&gait, 2., 1.));
        let still = walking_pose(&gait, 1., 0.);
        assert!(still.foot_l_y.abs() + still.foot_r_y.abs() < f32::EPSILON);
    }
}
