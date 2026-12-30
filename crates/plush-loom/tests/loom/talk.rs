use plush_loom::{Activity, Expression, Talk, activity_pose};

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
