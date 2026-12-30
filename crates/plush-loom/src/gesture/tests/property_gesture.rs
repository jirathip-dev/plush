use proptest::prelude::*;
use proptest::sample::select;

use super::any::{config, feet, finite, no_jump, pose, steps};
use crate::{BodyShape, Gesture, Look};

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_gesture_moves_smoothly_from_the_pose_and_back_and_leaves_feet_and_eyes(
        gesture in select(vec![
            Gesture::Strike,
            Gesture::Brace,
            Gesture::Aim,
            Gesture::Cast,
            Gesture::Recoil,
        ]),
        mut base in pose(),
        bends in prop::array::uniform2(-30.0_f32..30.0),
        other in finite(),
    ) {
        [base.knee_r, base.ankle_l] = bends;
        let shape = BodyShape::standard();
        let mut was = shape.articulate(&base, &Look::default());
        for t in steps() {
            let pose = gesture.sample(&base, t);
            prop_assert_eq!((&pose.eyes, feet(&shape, &pose)), (&base.eyes, feet(&shape, &base)));
            let now = shape.articulate(&pose, &Look::default());
            prop_assert!(no_jump(&now, &was), "{gesture:?} jumps at {t}");
            was = now;
        }
        let within = other > 0.0 && other < 1.0;
        prop_assert!(within || gesture.sample(&base, other) == base);
        prop_assert_eq!(gesture.sample(&base, f32::NAN), base);
    }
}
