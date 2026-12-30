use proptest::prelude::*;
use proptest::sample::select;

use crate::gesture::tests::any::{config, expression, feet, finite, no_jump, point, pose, steps};
use crate::{BodyShape, Face, Gaze, Look, Sides, Talk};

proptest! {
    #![proptest_config(config())]

    #[test]
    fn talk_moves_smoothly_from_the_pose_and_back_and_leaves_feet_gaze_and_blink(
        talk in select(&Talk::ALL[..]),
        mut base in pose().prop_filter("a talker stands", |pose| pose.y > -0.1),
        leg in prop::array::uniform2(-10.0_f32..10.0),
        expression in expression(),
        at in point(2.0),
        [pull, blink] in prop::array::uniform2(0.0_f32..1.0),
        other in finite(),
    ) {
        base.leg_l = leg;
        let (shape, blink) = (BodyShape::standard(), Sides::both(blink));
        let start = Face { gaze: Gaze { at, pull }, blink, ..expression.face() };
        let told = |face: Face| {
            let sides = [face.wide, face.squint, face.raise, face.knit, face.smile];
            sides.into_iter().map(|own| own.right).chain([face.open]).collect::<Vec<_>>()
        };
        let mut was = (shape.articulate(&base, &Look::default()), told(start));
        for t in steps() {
            let (pose, face) = (talk.sample(&base, t), talk.face(start, t));
            prop_assert_eq!(feet(&shape, &pose), feet(&shape, &base));
            prop_assert!(face.gaze.at.distance(at) < 1e-5 && (face.gaze.pull - pull).abs() < 1e-5);
            prop_assert!((face.blink.left - blink.left).abs() < 1e-5);
            let now = (shape.articulate(&pose, &Look::default()), told(face));
            let steady = now.1.iter().zip(&was.1).all(|(now, was)| (now - was).abs() < 0.12);
            prop_assert!(steady && no_jump(&now.0, &was.0), "{talk:?} jumps at {t}");
            was = now;
        }
        let within = other > 0.0 && other < 1.0;
        prop_assert!(within || (talk.sample(&base, other), talk.face(start, other)) == (base.clone(), start));
        prop_assert_eq!((talk.sample(&base, f32::NAN), talk.face(start, f32::NAN)), (base, start));
    }
}
