use plush_loom::{
    Activity, BodyShape, Cue, Expression, Foot, Gesture, Look, Mark, PartSlot, Quadruped, Reaction,
    activity_pose, gait_fraction, marks_crossed, walk_marks, walking_pose,
};

use crate::articulation::still;
use crate::gesture::ALL;
use crate::reaction::lowest;
use crate::{Result, plush};

fn passed(marks: &[Mark], from: f32, to: f32) -> Vec<Cue> {
    marks_crossed(marks, from, to)
        .map(|mark| mark.cue)
        .collect()
}

#[test]
fn a_clock_passes_each_mark_once_and_wraps_around_a_loop() {
    let marks = Reaction::Stagger.marks();
    let clock: Vec<f32> = (0..=7_u8).map(|i| f32::from(i) / 7.0).collect();
    let seen = clock.iter().zip(clock.iter().skip(1));
    let seen: Vec<_> = seen.flat_map(|(a, b)| passed(marks, *a, *b)).collect();
    assert_eq!(seen, marks.iter().map(|mark| mark.cue).collect::<Vec<_>>());
    let walk = walk_marks();
    assert_eq!(passed(&walk, 0.7, 0.3).len(), 2);
    assert_eq!(passed(&walk, 0.8, 0.1), []);
    assert_eq!(passed(&walk, f32::NAN, 0.5), []);
    assert_eq!(passed(&walk, f32::NEG_INFINITY, 0.5), []);
    assert_eq!(passed(&walk, 0.0, f32::INFINITY), []);
    assert_eq!(passed(&walk, 0.1, 0.25), [Cue::Footfall(Foot::Left)]);
    assert_eq!(passed(&walk, 0.25, 0.5), []);
    assert_eq!(passed(&walk, 0.5, 0.5), []);
    let cues = ALL.map(|gesture| gesture.marks()[0]);
    assert!(
        cues.iter()
            .zip(ALL)
            .all(|(mark, g)| mark.at.to_bits() == g.peak().to_bits())
    );
    assert_eq!(Gesture::Strike.marks()[0].cue, Cue::Impact);
    assert_eq!(Gesture::Cast.marks()[0].cue, Cue::Release);
}

#[test]
fn reaction_marks_sit_where_the_body_and_the_feet_touch_down() {
    let shape = BodyShape::standard();
    let base = activity_pose(Activity::Idle, Expression::Neutral, 0.0);
    let height = |reaction: Reaction, t: f32, of: fn(PartSlot) -> bool| {
        let pose = reaction.sample(&shape, &base, t);
        lowest(&shape.articulate(&pose, &Look::default()), of)
    };
    let body = |slot| matches!(slot, PartSlot::Torso | PartSlot::Tail | PartSlot::Head);
    for reaction in [Reaction::Knockdown, Reaction::Defeat] {
        let at = reaction.marks().last().map_or(f32::NAN, |mark| mark.at);
        assert!(height(reaction, at, body) < 0.02, "{reaction:?}");
        assert!(height(reaction, at - 0.08, body) > 0.05, "{reaction:?}");
    }
    let sole = |reaction: Reaction, side: usize, t: f32| {
        let pose = reaction.sample(&shape, &base, t);
        let shoes = shape.rig.skeleton(&pose, 0.0, 0.0).shoe;
        shoes.get(side).map_or(f32::NAN, |shoe| shoe.origin[1])
    };
    for reaction in [Reaction::Stagger, Reaction::GetUp] {
        for mark in reaction.marks() {
            let side = match mark.cue {
                Cue::Footfall(Foot::Left) => 0,
                Cue::Footfall(Foot::Right) => 1,
                _ => continue,
            };
            let down = sole(reaction, side, mark.at);
            let before = sole(reaction, side, mark.at - 0.06);
            assert!((down - sole(reaction, side, 1.0)).abs() < 1e-3);
            assert!(
                before > down + 5e-3,
                "{reaction:?} foot never lifts: {before}"
            );
        }
    }
}

#[test]
fn walk_marks_sit_where_a_lifted_foot_lands() -> Result {
    let gait = plush()?.spec().gait;
    let cycle = 4.0 * gait.stride_length;
    let height = |at: f32, side: usize| {
        let pose = walking_pose(&gait, at * cycle, 1.0);
        [pose.foot_l_y, pose.foot_r_y]
            .get(side)
            .copied()
            .unwrap_or(f32::NAN)
    };
    for (mark, side) in walk_marks().iter().zip([0, 1]) {
        assert!(height(mark.at - 0.02, side) > 0.0);
        assert!(height(mark.at + 0.02, side) <= 1e-5);
        assert!((gait_fraction(&gait, (3.0 + mark.at) * cycle) - mark.at).abs() < 1e-4);
    }
    let rig = Quadruped::default();
    for mark in Quadruped::marks() {
        let side = match mark.cue {
            Cue::Footfall(Foot::ForeLeft) => 0,
            Cue::Footfall(Foot::ForeRight) => 1,
            Cue::Footfall(Foot::HindLeft) => 2,
            _ => 3,
        };
        let height = |at: f32| {
            let feet = rig.walking(at * rig.cycle, 1.0, still(0.0)).feet;
            feet.get(side).map_or(f32::NAN, |foot| foot.y)
        };
        assert!(height(mark.at - 0.02) > 0.0 && height(mark.at + 0.02) <= 0.0);
    }
    Ok(())
}
