use loom_render::Vec3;
use plush_loom::{Activity, BodyShape, Expression, Face, Gaze, Look, Sides, Talk, activity_pose};

use crate::gesture::assert_continuous;

fn channels(face: &Face) -> [f32; 6] {
    [
        face.wide.right,
        face.squint.right,
        face.raise.right,
        face.knit.right,
        face.open,
        face.smile.right,
    ]
}

#[test]
fn talk_starts_and_ends_at_the_callers_pose_and_keeps_the_figure_standing() {
    let shape = BodyShape::standard();
    let mut base = activity_pose(Activity::Rest, Expression::Tired, 0.4);
    base.leg_l = [-9.0, 3.0];
    let feet = shape.rig.skeleton(&base, 0.0, 0.0).shoe;
    let start = Expression::Tired.face();
    for talk in Talk::ALL {
        for t in [-0.1, 0.0, 1.0, 1.1, f32::NAN, f32::INFINITY] {
            assert_eq!(talk.sample(&base, t), base);
            assert_eq!(talk.face(start, t), start);
        }
        let (mut prior, mut face) = (None, start);
        for step in 0..=200_u8 {
            let t = f32::from(step) / 200.0;
            let pose = talk.sample(&base, t);
            assert_eq!(pose, talk.sample(&base, t));
            assert_eq!(shape.rig.skeleton(&pose, 0.0, 0.0).shoe, feet);
            let frame = shape.articulate(&pose, &Look::default());
            if let Some((tool, hat)) = prior {
                assert_continuous(frame.tool_socket, tool);
                assert_continuous(frame.hat_socket, hat);
            }
            prior = Some((frame.tool_socket, frame.hat_socket));
            let now = talk.face(start, t);
            for (a, b) in channels(&now).into_iter().zip(channels(&face)) {
                assert!(
                    a.is_finite() && (a - b).abs() < 0.12,
                    "{talk:?} face jumps at {t}"
                );
            }
            face = now;
        }
    }
}

#[test]
fn each_gesture_reads_differently_in_body_and_face() {
    let base = activity_pose(Activity::Idle, Expression::Neutral, 0.0);
    let start = Expression::Neutral.face();
    for (i, talk) in Talk::ALL.iter().enumerate() {
        for other in Talk::ALL.iter().skip(i + 1) {
            assert_ne!(talk.sample(&base, 0.4), other.sample(&base, 0.4));
        }
        assert_ne!(talk.sample(&base, 0.4), base);
        assert_ne!(talk.face(start, 0.42), start, "{talk:?}");
    }
    let nods = |talk: Talk, axis: fn([f32; 3]) -> f32| {
        let at = |t: u8| axis(talk.sample(&base, f32::from(t) / 100.0).head);
        let turns = (1..99).filter(|&t| (at(t) - at(t - 1)) * (at(t + 1) - at(t)) < 0.0);
        turns.count()
    };
    assert!(nods(Talk::Agree, |head| head[0]) >= 5);
    assert!(nods(Talk::Refuse, |head| head[1]) >= 5);
}

#[test]
fn a_talking_figure_keeps_looking_where_the_host_says() {
    let start = Face {
        gaze: Gaze {
            at: Vec3::new(1.0, 0.4, 2.0),
            pull: 0.8,
        },
        blink: Sides::both(0.3),
        ..Expression::Tired.face()
    };
    for talk in Talk::ALL {
        for t in [0.1, 0.42, 0.95] {
            let now = talk.face(start, t);
            assert!(now.gaze.at.distance(start.gaze.at) < 1e-5, "{talk:?}");
            assert!((now.gaze.pull - 0.8).abs() < 1e-5, "{talk:?}");
            assert!((now.blink.left - 0.3).abs() < 1e-5, "{talk:?}");
        }
    }
}
