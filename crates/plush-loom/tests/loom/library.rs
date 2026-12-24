use std::f32::consts::FRAC_PI_2;

use plush_loom::{Activity, Expression, activity_pose, portrait_pose};
use plushspec::PlushRigPose;

use crate::articulation::{ACTIVITIES, EXPRESSIONS};
use crate::{Result, pose, poses};

fn turned(pose: &PlushRigPose) -> Vec<f32> {
    let arms = [pose.arm_l, pose.arm_r, [pose.elbow_l, pose.elbow_r]];
    let rest = [pose.tail, pose.lean, pose.y];
    pose.head
        .into_iter()
        .chain(arms.into_iter().flatten())
        .chain(rest)
        .collect()
}

fn assert_near(got: &PlushRigPose, want: &PlushRigPose, at: &str) {
    let off = turned(got).into_iter().zip(turned(want));
    assert!(off.into_iter().all(|(a, b)| (a - b).abs() < 1e-4), "{at}");
}

#[test]
fn every_activity_plays_the_key_poses_of_its_fixture_entry() -> Result {
    let library = poses()?;
    for activity in ACTIVITIES {
        let name = format!("activity.{activity:?}").to_lowercase();
        let mid = pose(&name)?;
        let swing = pose(&format!("{name}.swing"))?;
        let at = |phase| activity_pose(activity, Expression::Neutral, phase);
        assert_near(&at(FRAC_PI_2), &swing, &name);
        let bob = library.get(&format!("{name}.bob")).unwrap_or(&mid);
        assert_near(&at(0.0), bob, &name);
        assert_eq!((at(0.0).eyes, at(0.0).mouth), (mid.eyes, mid.mouth));
        assert_eq!(at(f32::NAN), at(0.0));
    }
    Ok(())
}

#[test]
fn an_expression_gives_its_eyes_and_mouth_unless_the_activity_has_its_own() -> Result {
    for expression in EXPRESSIONS {
        let still = pose(&format!("expression.{expression:?}").to_lowercase())?;
        assert_eq!(portrait_pose(expression), still);
        let carry = activity_pose(Activity::Carry, expression, 0.5);
        assert_eq!((&carry.eyes, carry.mouth), (&still.eyes, still.mouth));
        assert_eq!(activity_pose(Activity::Sleep, expression, 0.5).eyes, "shut");
        assert!(activity_pose(Activity::Celebrate, expression, 0.5).mouth.0);
    }
    Ok(())
}
