use super::{assert_abs_close, assert_close, load_neutral_plush, spec_root};
use plushspec::walk::{Feet, Level, Stance, Walk, Walker};
use plushspec::{Plush, PlushRigPose, sample_gait};
use serde::Deserialize;
use std::cell::Cell;
use std::collections::BTreeMap;
use std::error::Error;
use std::fs;

#[path = "walk_grounds.rs"]
mod walk_grounds;
#[path = "walk_noise.rs"]
mod walk_noise;

use walk_grounds::{Counting, DT, SPOT, grounds, walked};

#[derive(Deserialize)]
struct WalkFixture {
    schema_version: u32,
    tolerance: f32,
    ik_angle_tolerance: f32,
    plush: String,
    dt: f32,
    towards: [f32; 2],
    steps: usize,
    every: usize,
    grounds: BTreeMap<String, String>,
    walks: BTreeMap<String, Vec<Recorded>>,
}

#[derive(Deserialize)]
struct Recorded {
    step: usize,
    origin: [f32; 3],
    rotation: [[f32; 3]; 3],
    pose: serde_json::Value,
    ears: f32,
    speed: f32,
    arrived: bool,
}

#[derive(Clone, Copy)]
enum Tol {
    Scaled(f32),
    Fixed(f32),
}

fn close(got: &serde_json::Value, want: &serde_json::Value, tol: Tol, ik: f32, at: &str) {
    match (got, want) {
        (serde_json::Value::Object(g), serde_json::Value::Object(w)) => {
            assert_eq!(g.len(), w.len(), "{at}");
            for (key, w) in w {
                let field_tol = if matches!(key.as_str(), "legL" | "legR" | "kneeL" | "kneeR") {
                    Tol::Fixed(ik)
                } else {
                    tol
                };
                close(&g[key], w, field_tol, ik, &format!("{at}.{key}"));
            }
        }
        (serde_json::Value::Array(g), serde_json::Value::Array(w)) => {
            assert_eq!(g.len(), w.len(), "{at}");
            for (g, w) in g.iter().zip(w) {
                close(g, w, tol, ik, at);
            }
        }
        (serde_json::Value::Number(_), serde_json::Value::Number(_)) => {
            let number = |v: &serde_json::Value| serde_json::from_value::<f32>(v.clone()).ok();
            match (number(got), number(want), tol) {
                (Some(g), Some(w), Tol::Scaled(t)) => assert_close(g, w, t, at),
                (Some(g), Some(w), Tol::Fixed(t)) => assert_abs_close(g, w, t, at),
                _ => assert_eq!(got, want, "{at}"),
            }
        }
        _ => assert_eq!(got, want, "{at}"),
    }
}

#[test]
fn walks_match_the_fixture() -> Result<(), Box<dyn Error>> {
    let raw = fs::read_to_string(spec_root().join("fixtures/walk-conformance-v1.json"))?;
    let fixture: WalkFixture = serde_json::from_str(&raw)?;
    assert_eq!(fixture.schema_version, 1);
    let plush = Plush::read(&fs::read_to_string(
        spec_root().join("fixtures").join(&fixture.plush),
    )?)?;
    assert_eq!((fixture.dt, fixture.towards), (DT, SPOT));
    assert_eq!(
        fixture.grounds.keys().collect::<Vec<_>>(),
        ["kerb", "level", "ramp"]
    );
    let tol = fixture.tolerance;
    let ik = fixture.ik_angle_tolerance;
    for (name, ground) in grounds() {
        let want = fixture.walks.get(name).ok_or(name)?;
        let got: Vec<(usize, Stance)> = walked(&plush, ground, fixture.steps)
            .into_iter()
            .enumerate()
            .map(|(i, s)| (i + 1, s))
            .filter(|(step, _)| step % fixture.every == 0)
            .collect();
        assert_eq!(got.len(), want.len(), "{name}");
        for ((step, stance), w) in got.iter().zip(want) {
            let at = format!("{name} step {step}");
            assert_eq!(*step, w.step, "{at}");
            let place = &stance.place.world;
            for (g, w) in place.origin.iter().zip(w.origin) {
                assert_close(*g, w, tol, &at);
            }
            for (g, w) in place
                .rotation
                .iter()
                .flatten()
                .zip(w.rotation.iter().flatten())
            {
                assert_close(*g, *w, tol, &at);
            }
            close(
                &serde_json::to_value(&stance.pose)?,
                &w.pose,
                Tol::Scaled(tol),
                ik,
                &at,
            );
            assert_close(stance.ears, w.ears, tol, &at);
            assert_close(stance.speed, w.speed, tol, &at);
            assert_eq!(stance.arrived, w.arrived, "{at}");
        }
    }
    Ok(())
}

fn ankles(plush: &Plush, stance: &Stance) -> [[f32; 3]; 2] {
    let sk = plush.skeleton(&stance.pose, [0.0, 0.0]);
    sk.shoe.map(|shoe| stance.place.world.then(&shoe).origin)
}

fn planted(stance: &Stance) -> [bool; 2] {
    let swing = stance.pose.tail - PlushRigPose::default().tail;
    let still = stance.speed <= 0.0;
    [still || swing <= 0.0, still || swing >= 0.0]
}

#[test]
fn planted_feet_stay_put_on_the_ground_they_land_on() -> Result<(), Box<dyn Error>> {
    let plush = load_neutral_plush()?;
    let rig = &plush.spec().rig;
    let rest = rig.hip_joint[1] + rig.knee[1] + rig.ankle[1];
    for (name, ground) in grounds() {
        let stances = walked(&plush, ground, 300);
        let mut landings = 0;
        for pair in stances.windows(2) {
            let [before, now] = pair else { continue };
            let held = planted(before).into_iter().zip(planted(now));
            for ((was, is), (from, to)) in
                held.zip(ankles(&plush, before).into_iter().zip(ankles(&plush, now)))
            {
                if !is {
                    continue;
                }
                let floor = ground.at(to[0], to[2]).height + rest;
                assert_close(
                    to[1],
                    floor,
                    1e-4,
                    &format!("{name}: a planted ankle sits on the ground"),
                );
                if was {
                    for (a, b) in from.iter().zip(to) {
                        assert_close(
                            b,
                            *a,
                            1e-4,
                            &format!("{name}: a planted foot does not move"),
                        );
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
fn on_a_level_floor_at_full_pace_the_walk_is_the_gait_of_math_5() -> Result<(), Box<dyn Error>> {
    let plush = load_neutral_plush()?;
    let gait = plush.spec().gait;
    let pose = PlushRigPose::default();
    let walk = Walk {
        towards: Some([0.0, 50.0]),
        pose: &pose,
        feet: Feet::Placed,
    };
    let mut walker = Walker::new(&plush, [0.0, 0.0], 0.0);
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
        assert_close(
            (stance.pose.arm_r[0] - pose.arm_r[0]).to_radians(),
            want.arm_r_swing,
            tol,
            "arm",
        );
        assert_close(
            (stance.pose.roll - pose.roll).to_radians(),
            want.torso_roll,
            tol,
            "roll",
        );
        assert_close(stance.pose.y - pose.y, want.pelvis_y_offset, tol, "bob");
        assert_close(stance.ears, want.ear_bounce, tol, "ears");
        checked += 1;
    }
    assert!(checked > 100, "{checked} steps at full pace");
    Ok(())
}

#[test]
fn it_arrives_and_asks_the_ground_at_most_three_times_a_step() -> Result<(), Box<dyn Error>> {
    let plush = load_neutral_plush()?;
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
                towards: Some(SPOT),
                pose: &sit,
                feet,
            };
            let mut walker = Walker::new(&plush, [0.0, 0.0], 0.0);
            let mut last = None;
            for _ in 0..600 {
                counting.asked.set(0);
                last = Some(walker.step(DT, &walk, &counting));
                assert!(
                    counting.asked.get() <= 3,
                    "{name}: asked {}",
                    counting.asked.get()
                );
            }
            let stance = last.ok_or("no step")?;
            assert!(stance.arrived, "{name} {feet:?}");
            assert!(stance.speed <= 0.0, "{name} {feet:?}: still moving");
            let [x, _, z] = stance.place.world.origin;
            assert!((x - SPOT[0]).hypot(z - SPOT[1]) <= 0.03, "{name} {feet:?}");
            if feet == Feet::AsPosed {
                assert_eq!(stance.pose, sit, "{name}: the legs are the pose's");
                assert_close(
                    stance.place.world.origin[1],
                    ground.at(x, z).height,
                    1e-6,
                    name,
                );
            }
        }
    }
    Ok(())
}

#[test]
#[should_panic(expected = "pose.kneeR")]
fn ik_angle_tolerance_does_not_scale_with_large_angles() {
    let want = serde_json::json!({ "kneeR": 123.7_f32, "legL": [-100.7_f32, 0.0_f32] });
    let within = serde_json::json!({ "kneeR": 123.704_f32, "legL": [-100.704_f32, 0.004_f32] });
    close(&within, &want, Tol::Scaled(1e-5), 0.005, "within");
    let over = serde_json::json!({ "kneeR": 123.71_f32, "legL": [-100.7_f32, 0.0_f32] });
    close(&over, &want, Tol::Scaled(1e-5), 0.005, "pose");
}

#[test]
#[should_panic(expected = "pose.legL")]
fn ik_array_tolerance_does_not_scale_with_large_angles() {
    let want = serde_json::json!({ "legL": [-100.7_f32, 0.0_f32] });
    let got = serde_json::json!({ "legL": [-100.71_f32, 0.0_f32] });
    close(&got, &want, Tol::Scaled(1e-5), 0.005, "pose");
}
