use plush_loom::{Activity, Expression, FootedWalker, PoseBlender, SurfaceQuery, activity_pose};
use plushspec::PlushRigPose;
use plushspec::walk::Ground;

use crate::{Figure, Result, figure};

const DT: f32 = 1.0 / 30.0;

fn stairs(_x: f32, z: f32) -> (f32, [f32; 2]) {
    (0.08 * (z / 0.3).floor().max(0.0), [0.0, 0.0])
}

fn slope(_x: f32, z: f32) -> (f32, [f32; 2]) {
    (0.25 * z, [0.0, 0.25])
}

fn level(_x: f32, _z: f32) -> (f32, [f32; 2]) {
    (0.0, [0.0, 0.0])
}

fn walk(ground: fn(f32, f32) -> (f32, [f32; 2])) -> Result<(Vec<[f32; 2]>, f32)> {
    let Figure { gait, rig } = figure()?;
    let ground = SurfaceQuery::new(ground);
    let mut walker = FootedWalker::new(&rig, gait, [0.0, 0.0], 0.0);
    let (mut gaps, mut height) = (Vec::new(), 0.0);
    for _ in 0..120 {
        let towards = Some([0.0, 3.0]);
        let stance = walker.step(DT, towards, Activity::Walk, Expression::Neutral, &ground);
        let skeleton = rig.skeleton(&stance.pose, 0.0, 0.0);
        let [l, r] = skeleton.shoe.each_ref().map(|shoe| {
            let p = stance.place.world.then(shoe).origin;
            p[1] - ground.at(p[0], p[2]).height
        });
        gaps.push([l.min(r), l.max(r)]);
        height = stance.place.world.origin[1];
    }
    Ok((gaps, height))
}

#[test]
fn a_foot_stays_planted_on_level_stairs_and_slopes() -> Result {
    let (flat, _) = walk(level)?;
    let contact = flat.first().map_or(f32::NAN, |[low, _]| *low);
    for ground in [level, stairs, slope] {
        let (gaps, height) = walk(ground)?;
        for [low, high] in gaps {
            assert!(
                (low - contact).abs() < 1e-3,
                "planted foot off the ground: {low}"
            );
            assert!(
                high >= contact - 1e-3,
                "swinging foot below the ground: {high}"
            );
        }
        assert!(height.is_finite());
    }
    assert!(walk(stairs)?.1 > 0.3 && walk(slope)?.1 > 0.3);
    Ok(())
}

#[test]
fn blending_holds_on_bad_time_and_moves_monotonically() {
    let start = activity_pose(Activity::Idle, Expression::Neutral, 0.0);
    let goal = activity_pose(Activity::Celebrate, Expression::Happy, 0.0);
    let mut blender = PoseBlender::new(start.clone(), f32::NAN);
    for dt in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        assert_eq!(blender.step(&goal, dt).arm_l, start.arm_l);
    }
    let mut last = start.arm_l[0];
    for _ in 0..60 {
        let now = blender.step(&goal, DT).arm_l[0];
        assert!(now <= last && now >= goal.arm_l[0]);
        last = now;
    }
    assert!((last - goal.arm_l[0]).abs() < 0.1);
    assert!(blender.pose().mouth.0, "the face takes the goal at once");
}

#[test]
fn a_walker_tilts_its_feet_to_the_slope_and_wears_the_expression() -> Result {
    let Figure { gait, rig } = figure()?;
    let mut walker = FootedWalker::new(&rig, gait, [0.0; 2], 0.0);
    let ground = SurfaceQuery::new(|x, z| (0.2 * z + 0.05 * x, [0.05, 0.2]));
    let mut step = |activity| {
        walker.step(
            0.05,
            Some([0.0, 2.0]),
            activity,
            Expression::Focused,
            &ground,
        )
    };
    for _ in 0..30 {
        step(Activity::Walk);
    }
    let walking = step(Activity::Walk);
    assert!(walking.place.world.origin[1] > 0.05);
    assert!(walking.pose.ankle_l.abs() > 1.0);
    assert_eq!(walking.pose.eyes, "narrow");
    let asleep = step(Activity::Sleep);
    assert_eq!((asleep.pose.leg_l, asleep.pose.ankle_l), ([0.0; 2], 0.0));
    Ok(())
}

#[test]
fn a_walkers_motion_runs_on_with_time_and_holds_on_bad_time() -> Result {
    let ground = SurfaceQuery::new(level);
    let Figure { gait, rig } = figure()?;
    let mut walker = FootedWalker::new(&rig, gait, [0.0; 2], 0.0);
    let mut settled = |dt| {
        walker.step(dt, None, Activity::Work, Expression::Neutral, &ground);
        walker.pose().clone()
    };
    let at = |seconds: f32| {
        let phase = (5.2 * seconds).rem_euclid(std::f32::consts::TAU);
        activity_pose(Activity::Work, Expression::Neutral, phase)
    };
    let near = |got: &PlushRigPose, want: &PlushRigPose| {
        let mut pairs = got.arm_l.iter().zip(&want.arm_l);
        pairs.all(|(a, b)| (a - b).abs() < 1e-2)
    };
    assert!(!near(&at(2.0), &at(4.5)), "the two times look alike");
    for bad in [f32::NAN, f32::INFINITY] {
        let mut lost = at(2.0);
        lost.arm_l = [bad; 2];
        assert!(!near(&lost, &at(2.0)) && !near(&lost, &lost), "{bad}");
    }
    assert!(near(&settled(2.0), &at(2.0)));
    let last = settled(2.5);
    assert!(near(&last, &at(4.5)));
    for dt in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        assert_eq!(settled(dt), last, "{dt}");
    }
    assert!(near(&settled(2.0), &at(6.5)), "bad time moved the clock");
    Ok(())
}
