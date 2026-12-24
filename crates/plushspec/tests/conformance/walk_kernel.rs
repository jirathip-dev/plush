use super::{assert_abs_close, assert_close, load_neutral_plush, spec_root};
use plushspec::walk::{Feet, Ground, GroundPoint, Level, Stance, Walk, Walker};
use plushspec::{Plush, PlushRigPose};
use serde::Deserialize;
use serde_json::Value;
use std::error::Error;
use std::fs;

#[derive(Deserialize)]
struct Fixture {
    schema_version: u32,
    tolerance: f32,
    ik_angle_tolerance: f32,
    fields: Vec<String>,
    walks: Vec<Run>,
}

#[derive(Deserialize)]
struct Run {
    name: String,
    gait: Value,
    rig: Value,
    at: [f32; 2],
    heading: f32,
    pose: PlushRigPose,
    ground: Floor,
    legs: Vec<Leg>,
    stances: Vec<Recorded>,
}

#[derive(Deserialize)]
struct Floor {
    height: f32,
    rise: [f32; 2],
    slope: [f32; 2],
    kerb: Option<f32>,
}

#[derive(Deserialize)]
struct Leg {
    steps: usize,
    dt: f32,
    towards: Option<[f32; 2]>,
    #[serde(default)]
    posed: bool,
}

#[derive(Deserialize)]
struct Recorded {
    step: usize,
    arrived: bool,
    values: Vec<f32>,
}

impl Ground for Floor {
    fn at(&self, x: f32, z: f32) -> GroundPoint {
        let kerb = if self.kerb.is_some_and(|k| z >= k) {
            0.05
        } else {
            0.0
        };
        GroundPoint {
            height: self.height + self.rise[0] * x + self.rise[1] * z + kerb,
            slope: self.slope,
        }
    }
}

fn values(stance: &Stance) -> [f32; 20] {
    let (world, p) = (&stance.place.world, &stance.pose);
    let [x, y, z] = world.origin;
    let [[cos, _, sin], ..] = world.rotation;
    [
        x,
        y,
        z,
        sin,
        cos,
        p.y,
        p.roll,
        p.arm_l[0],
        p.arm_r[0],
        p.tail,
        stance.ears,
        stance.speed,
        p.ankle_l,
        p.ankle_r,
        p.leg_l[0],
        p.leg_l[1],
        p.leg_r[0],
        p.leg_r[1],
        p.knee_l,
        p.knee_r,
    ]
}

fn plush(run: &Run) -> Result<Plush, Box<dyn Error>> {
    let raw = fs::read_to_string(spec_root().join("fixtures/neutral-plush.plush.json"))?;
    let mut tree: Value = serde_json::from_str(&raw)?;
    for (at, given) in [("/gait", &run.gait), ("/rig", &run.rig)] {
        let into = tree.pointer_mut(at).and_then(Value::as_object_mut);
        let given = given.as_object().ok_or(at)?.clone();
        into.ok_or(at)?.extend(given);
    }
    Ok(Plush::read(&tree.to_string())?)
}

fn walked(run: &Run) -> Result<Vec<Stance>, Box<dyn Error>> {
    let mut walker = Walker::new(&plush(run)?, run.at, run.heading);
    let mut out = Vec::new();
    for leg in &run.legs {
        let walk = Walk {
            towards: leg.towards,
            pose: &run.pose,
            feet: if leg.posed {
                Feet::AsPosed
            } else {
                Feet::Placed
            },
        };
        out.extend((0..leg.steps).map(|_| walker.step(leg.dt, &walk, &run.ground)));
    }
    Ok(out)
}

#[test]
fn generic_walks_match_the_worked_out_ones() -> Result<(), Box<dyn Error>> {
    let raw = fs::read_to_string(spec_root().join("fixtures/walk-kernel-conformance-v2.json"))?;
    let fixture: Fixture = serde_json::from_str(&raw)?;
    assert_eq!(fixture.schema_version, 2);
    for run in &fixture.walks {
        let stances = walked(run)?;
        assert_ne!(run.stances.len(), 0, "{}", run.name);
        for want in &run.stances {
            let got = stances.get(want.step - 1).ok_or("step")?;
            assert_eq!(got.arrived, want.arrived, "{} {}", run.name, want.step);
            let got = values(got);
            assert_eq!(
                (got.len(), got.len()),
                (want.values.len(), fixture.fields.len())
            );
            for ((field, g), w) in fixture.fields.iter().zip(got).zip(&want.values) {
                let at = format!("{}, step {}: {field}", run.name, want.step);
                if field.starts_with("leg") || field.starts_with("knee") {
                    assert_abs_close(g, *w, fixture.ik_angle_tolerance, &at);
                } else {
                    assert_close(g, *w, fixture.tolerance, &at);
                }
            }
        }
    }
    Ok(())
}

#[test]
fn it_stands_at_the_arriving_distance_and_sets_out_past_it() -> Result<(), Box<dyn Error>> {
    let plush = load_neutral_plush()?;
    let pose = PlushRigPose::default();
    for (x, arrived) in [(0.03, true), (0.030_001, false)] {
        let walk = Walk {
            towards: Some([x, 0.0]),
            pose: &pose,
            feet: Feet::Placed,
        };
        let stance = Walker::new(&plush, [0.0; 2], 0.0).step(0.1, &walk, &Level(0.0));
        assert_eq!(stance.arrived, arrived, "{x}");
    }
    Ok(())
}
