use super::walk_grounds::{Counting, DT, SPOT, TURN_FROM, TURN_TO, grounds, to, turned, walked};
use super::{Checked, Figure, assert_close, walk_fixture};
use plushspec::walk::{Feet, Level, Stance, Walk};
use plushspec::{PlushRigPose, sample_gait};
use std::cell::Cell;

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

fn ankles(figure: &Figure, stance: &Stance) -> [[f32; 3]; 2] {
    let sk = figure.rig.skeleton(&stance.pose, 0.0, 0.0);
    sk.shoe.map(|shoe| stance.place.world.then(&shoe).origin)
}

fn planted(stance: &Stance) -> [bool; 2] {
    let swing = stance.pose.tail - PlushRigPose::default().tail;
    let still = stance.speed <= 0.0;
    [still || swing <= 0.0, still || swing >= 0.0]
}

#[test]
fn planted_feet_stay_put_on_the_ground_they_land_on() -> Checked {
    let figure = Figure::neutral()?;
    let rest = figure.ankle();
    for (name, ground) in grounds() {
        let stances = walked(&figure, ground, 300);
        let mut landings = 0;
        for pair in stances.windows(2) {
            let [before, now] = pair else { continue };
            let held = planted(before).into_iter().zip(planted(now));
            for ((was, is), (from, to)) in held.zip(
                ankles(&figure, before)
                    .into_iter()
                    .zip(ankles(&figure, now)),
            ) {
                if !is {
                    continue;
                }
                let floor = ground.at(to[0], to[2]).height + rest;
                let told = format!("{name}: a planted ankle sits on the ground and does not move");
                assert_close(to[1], floor, 1e-4, &told);
                if was {
                    for (a, b) in from.iter().zip(to) {
                        assert_close(b, *a, 1e-4, &told);
                    }
                } else {
                    landings += 1;
                }
            }
        }
        assert!(landings >= 4, "{name}: {landings} landings");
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

#[test]
fn it_arrives_and_asks_the_ground_at_most_three_times_a_step() -> Checked {
    let figure = Figure::neutral()?;
    let sit = PlushRigPose {
        y: -0.25,
        ..PlushRigPose::default()
    };
    for feet in [Feet::Placed, Feet::AsPosed] {
        for (name, ground) in grounds() {
            let counting = Counting {
                ground,
                asked: Cell::new(0),
            };
            let walk = Walk {
                feet,
                ..to(SPOT, &sit)
            };
            let mut walker = figure.walker([0.0, 0.0], 0.0);
            let mut last = None;
            for _ in 0..600 {
                counting.asked.set(0);
                last = Some(walker.step(DT, &walk, &counting));
                let asked = counting.asked.get();
                assert!(asked <= 3, "{name}: asked {asked}");
            }
            let stance = last.ok_or("no step")?;
            assert!(stance.arrived, "{name} {feet:?}");
            assert!(stance.speed <= 0.0, "{name} {feet:?}: still moving");
            let [x, y, z] = stance.place.world.origin;
            assert!((x - SPOT[0]).hypot(z - SPOT[1]) <= 0.03, "{name} {feet:?}");
            if feet == Feet::AsPosed {
                assert_eq!(stance.pose, sit, "{name}: the legs are the pose's");
                assert_close(y, ground.at(x, z).height, 1e-6, name);
            }
        }
    }
    Ok(())
}
