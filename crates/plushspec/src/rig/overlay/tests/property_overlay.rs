use super::*;
use crate::sample_gait;
use crate::tests::cycles::{config, finite};
use crate::tests::{fail, neutral, pose};
use proptest::prelude::*;

proptest! {
    #![proptest_config(config())]

    #[test]
    fn idle_life_stays_in_its_range_and_repeats_with_every_breath(
        seconds in prop_oneof![0.0_f32..100.0, finite()],
        phase in prop_oneof![0.0_f32..1.0, finite()],
    ) {
        let idle = Idle::sample(seconds, phase);
        prop_assert!(idle.breath.abs() <= 1.0 && idle.sway.abs() <= 1.0, "{idle:?}");
        prop_assert!((0.0..=1.0).contains(&idle.blink), "{idle:?}");
        if (0.0..100.0).contains(&seconds) && (0.0..1.0).contains(&phase) {
            let breath = Idle::sample(seconds + 3.6 + 0.6 * phase, phase).breath;
            let sway = Idle::sample(seconds + 5.1 + 0.8 * phase, phase).sway;
            prop_assert!((breath - idle.breath).abs() < 1e-3 && (sway - idle.sway).abs() < 1e-3);
        }
    }

    #[test]
    fn an_overlay_adds_the_same_to_any_pose_and_leaves_its_legs_and_head(
        base in pose(),
        [turn, speed] in prop::array::uniform2(0.0_f32..6.0),
        [breath, blink, sway] in prop::array::uniform3(-1.0_f32..1.0),
    ) {
        let gait = sample_gait(&neutral().map_err(fail)?.gait, turn, speed);
        let moved = |pose: &PlushRigPose| {
            [pose.y, pose.roll, pose.arm_l[0], pose.arm_r[0], pose.tail]
        };
        let still = PlushRigPose::default();
        let idle = Idle { breath, blink, sway };
        let [own, other] = [&base, &still].map(|pose| overlay(pose, &gait, idle));
        let by = moved(&own).into_iter().zip(moved(&base)).map(|(now, was)| now - was);
        let wanted = moved(&other).into_iter().zip(moved(&still)).map(|(now, was)| now - was);
        prop_assert!(by.zip(wanted).all(|(by, wanted)| (by - wanted).abs() < 1e-3));
        let mut back = own;
        (back.y, back.roll, back.tail) = (base.y, base.roll, base.tail);
        (back.arm_l[0], back.arm_r[0]) = (base.arm_l[0], base.arm_r[0]);
        prop_assert_eq!(back, base);
    }
}
