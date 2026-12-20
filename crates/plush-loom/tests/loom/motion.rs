use plush_loom::{
    Activity, Expression, FootedWalker, Idle, PoseBlender, SurfaceQuery, activity_pose,
    compose_pose, walking_pose,
};
use plushspec::walk::Ground;

use crate::articulation::still;
use crate::{Result, plush};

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
    let plush = plush()?;
    let ground = SurfaceQuery::new(ground);
    let mut walker = FootedWalker::new(&plush, [0.0, 0.0], 0.0);
    let (mut gaps, mut height) = (Vec::new(), 0.0);
    for _ in 0..120 {
        let towards = Some([0.0, 3.0]);
        let stance = walker.step(DT, towards, Activity::Walk, Expression::Neutral, &ground);
        let skeleton = plush.skeleton(&stance.pose, [0.0; 2]);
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
fn compose_pose_overlays_gait_and_idle_channels() -> Result {
    let plush = plush()?;
    let base = activity_pose(Activity::Walk, Expression::Focused, 0.0);
    let rest = walking_pose(&plush.spec().gait, 0.0, 0.0);
    assert_eq!(compose_pose(&base, &rest, still(0.0)), base);
    let stride = walking_pose(&plush.spec().gait, 0.1, 1.0);
    let live = Idle {
        breath: 1.0,
        blink: 0.0,
        sway: 1.0,
    };
    let out = compose_pose(&base, &stride, live);
    assert!((out.y - base.y).abs() > 1e-4);
    assert!((out.roll - base.roll).abs() > 1e-3);
    assert!((out.tail - base.tail).abs() > 1e-3);
    assert!((out.arm_l[0] - base.arm_l[0]).abs() + (out.arm_r[0] - base.arm_r[0]).abs() > 1e-3);
    assert_eq!(out.eyes, base.eyes);
    Ok(())
}
