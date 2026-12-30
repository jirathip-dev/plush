use super::walk_grounds::{DT, SPOT, TURN_FROM, TURN_TO, grounds, to, turned, walked};
use super::{Checked, Figure, assert_close, walk_fixture};
use plushspec::walk::Level;
use plushspec::{PlushRigPose, sample_gait};

#[test]
fn walks_match_the_fixture() -> Checked {
    let fixture = walk_fixture::read()?;
    assert_eq!(fixture.schema_version, 2);
    assert_eq!(fixture.figure, "neutral-figure.json");
    let figure = Figure::neutral()?;
    assert_eq!((fixture.dt, fixture.towards), (DT, SPOT));
    let turn = &fixture.turn;
    assert_eq!((turn.heading, turn.towards), (TURN_FROM, TURN_TO));
    let names = ["kerb", "level", "ramp"];
    assert_eq!(fixture.grounds.keys().collect::<Vec<_>>(), names);
    for walks in [&fixture.walks, &turn.walks] {
        assert_eq!(walks.keys().collect::<Vec<_>>(), names);
    }
    for (name, ground) in grounds() {
        let straight = walked(&figure, ground, fixture.steps);
        let want = fixture.walks.get(name).ok_or(name)?;
        fixture.assert_matches(name, &straight, want)?;
        let turned = turned(&figure, ground, turn.steps);
        let want = turn.walks.get(name).ok_or(name)?;
        fixture.assert_matches(&format!("{name}, turning"), &turned, want)?;
    }
    Ok(())
}

#[test]
fn on_a_level_floor_at_full_pace_the_walk_is_the_gait_of_math_2() -> Checked {
    let figure = Figure::neutral()?;
    let gait = figure.gait;
    let pose = PlushRigPose::default();
    let walk = to([0.0, 50.0], &pose);
    let mut walker = figure.walker([0.0, 0.0], 0.0);
    let mut checked = 0;
    for _ in 0..240 {
        let stance = walker.step(DT, &walk, &Level(0.0));
        if stance.speed < 1.0 {
            continue;
        }
        let sin = -(stance.pose.arm_l[0] - pose.arm_l[0]).to_radians() / gait.arm_swing;
        let cos = (stance.pose.tail - pose.tail).to_radians() / gait.tail_sway;
        let want = sample_gait(&gait, sin.atan2(cos), 1.0);
        let tol = 1e-4;
        let arm = (stance.pose.arm_r[0] - pose.arm_r[0]).to_radians();
        let roll = (stance.pose.roll - pose.roll).to_radians();
        assert_close(arm, want.arm_r_swing, tol, "arm");
        assert_close(roll, want.torso_roll, tol, "roll");
        assert_close(stance.pose.y - pose.y, want.pelvis_y_offset, tol, "bob");
        assert_close(stance.ears, want.ear_bounce, tol, "ears");
        checked += 1;
    }
    assert!(checked > 100, "{checked} steps at full pace");
    Ok(())
}
