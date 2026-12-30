use plush_loom::{Activity, Arms, BodyShape, Expression, activity_pose};

const REST: Arms =
    Arms::new(0.0, [-8.0, 12.0], [-4.0, -12.0], [26.0, 14.0]).body([0.0, 0.0, 0.0], -4.0);
const WORK: [Arms; 2] = [
    Arms::new(0.3, [-90.0, 5.0], [-60.0, -5.0], [40.0, 50.0]).body([10.0, 6.0, 0.2], 30.0),
    Arms::new(0.7, [-20.0, 8.0], [-30.0, -9.0], [10.0, 20.0]).body([20.0, 9.0, 0.1], -40.0),
];

fn far(one: Arms, other: Arms) -> f32 {
    let all = |of: Arms| {
        let body = [of.lean, of.nod, of.low, of.tip];
        [of.right.as_slice(), &of.left, &of.bend, &body].concat()
    };
    let gaps = all(one).into_iter().zip(all(other));
    gaps.map(|(a, b)| (a - b).abs()).fold(0.0, f32::max)
}

#[test]
fn work_passes_each_of_its_moments_and_a_thing_tips_as_told() {
    assert!((REST.tip + 4.0).abs() < f32::EPSILON);
    for moment in WORK {
        let there = Arms::sample(&WORK, REST, moment.at);
        assert!(far(there, moment) < 1e-4, "{there:?}");
    }
}

#[test]
fn work_never_jumps() {
    let at = |n: u16| Arms::sample(&WORK, REST, f32::from(n) / 1000.0);
    for n in 0..1000 {
        let gap = far(at(n), at(n + 1));
        assert!(gap < 0.7, "{gap} at {n}");
    }
}

fn pitch<const N: usize>(moments: [[f32; 2]; N], progress: f32) -> f32 {
    let raised = |[at, pitch]: [f32; 2]| Arms::new(at, [pitch, 0.0], [0.0; 2], [0.0; 2]);
    Arms::sample(&moments.map(raised), raised([0.0; 2]), progress).right[0]
}

#[test]
fn work_starts_and_ends_at_rest_without_a_jump_wherever_its_moments_are() {
    for at in [0.0, 0.0005, 0.5, 0.9995, 1.0, 1.5, -0.5] {
        for progress in [-1.0, 0.0, 1e-6, 0.999_999, 1.0, 1.0001] {
            let now = pitch([[at, 30.0], [at, -90.0]], progress);
            assert!(now.abs() < 0.01, "{at} at {progress}: {now}");
        }
    }
}

#[test]
fn work_passes_moments_that_are_close_or_at_one_time() {
    for gap in [0.1, 1e-3, 5e-4, 1e-5, 0.0] {
        let at = |progress| pitch([[0.5, -90.0], [0.5 + gap, 30.0]], progress);
        let half = at(0.5 + gap * 0.5) + if gap > 0.0 { 30.0 } else { 90.0 };
        let gaps = [at(0.5) + 90.0, half, at(0.500_001 + gap) - 30.0];
        assert!(gaps.iter().all(|gap| gap.abs() < 1.0), "{gap}: {gaps:?}");
    }
}

#[test]
fn a_lying_toy_works_with_its_arms_and_keeps_its_legs_and_its_place() {
    let (shape, [work, _]) = (BodyShape::standard(), WORK);
    let mut base = activity_pose(Activity::Idle, Expression::Neutral, 0.0);
    (base.lie.0, base.leg_l, base.knee_r) = (true, [-20.0, 4.0], 12.0);
    assert_eq!(Arms::of(&base, 0.0).on(&shape, &base, 0.5), base);
    let mut posed = work.on(&shape, &base, 0.5);
    assert_eq!(
        (posed.arm_r, posed.lean),
        (work.right, base.lean + work.lean)
    );
    posed = Arms::of(&base, 0.0).on(&shape, &posed, 0.5);
    (posed.lean, posed.head) = (base.lean, base.head);
    assert_eq!(posed, base);
}

#[test]
fn arms_put_on_a_pose_are_the_arms_it_has_and_its_feet_stay() {
    let shape = BodyShape::standard();
    let base = activity_pose(Activity::Idle, Expression::Neutral, 0.0);
    let [_, low] = WORK;
    let low = low.body([20.0, 9.0, 0.1], 0.0);
    let posed = low.on(&shape, &base, 0.5);
    let own = Arms::of(&posed, 0.0);
    assert_eq!(
        (own.right, own.left, own.bend),
        (low.right, low.left, low.bend)
    );
    assert!((posed.lean - base.lean - 20.0).abs() < 1e-4);
    assert!((posed.head[0] - base.head[0] - 9.0).abs() < 1e-4);
    assert!((base.y - posed.y - 0.05).abs() < 1e-4);
    let feet = |pose| shape.rig.skeleton(pose, 0.0, 0.0).shoe;
    for (now, before) in feet(&posed).iter().zip(&feet(&base)) {
        for (a, b) in now.origin.iter().zip(&before.origin) {
            assert!((a - b).abs() < 0.01, "a foot moved from {b} to {a}");
        }
    }
}
