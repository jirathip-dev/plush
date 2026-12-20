use std::collections::BTreeMap;

use loom_procgen::Sdf;
use loom_render::Vec3;
use plush_loom::Figure;
use plushspec::{BodyChannels, PlushRigSkeleton};
use serde::Deserialize;

use crate::{Result, dressed, plush, poses, read};

#[derive(Deserialize)]
struct Bodies {
    tolerance: f32,
    skeleton: Vec<Case<BTreeMap<String, serde_json::Value>>>,
    cases: Vec<Case<Expected>>,
}

#[derive(Deserialize)]
struct Case<T> {
    #[serde(default)]
    name: String,
    pose: String,
    #[serde(default)]
    outfit: bool,
    yaw: f32,
    pitch: f32,
    #[serde(default)]
    point: [f32; 3],
    #[serde(default)]
    channels: BTreeMap<String, f32>,
    #[serde(default)]
    look: [f32; 2],
    #[serde(default)]
    poke_at: [f32; 3],
    expected: T,
}

#[derive(Deserialize)]
struct Expected {
    distance: f32,
    surface: Surface,
}

#[derive(Deserialize)]
struct Surface {
    alb: [f32; 3],
    spec: f32,
    gloss: f32,
    wrap: f32,
    sheen: f32,
    emit: [f32; 3],
}

fn close(actual: f32, expected: f32, tolerance: f32, label: &str) {
    let delta = (actual - expected).abs();
    assert!(
        delta <= tolerance * expected.abs().max(1.0),
        "{label}: {actual}, expected {expected}, off by {delta}"
    );
}

fn close3(actual: [f32; 3], expected: [f32; 3], tolerance: f32, label: &str) {
    for (a, e) in actual.into_iter().zip(expected) {
        close(a, e, tolerance, label);
    }
}

fn joints(skeleton: &PlushRigSkeleton) -> [(&'static str, [f32; 3]); 9] {
    let [tx, ty, tz, _] = skeleton.tail[3];
    [
        ("hips", skeleton.hips.origin),
        ("head", skeleton.head.origin),
        ("shin_L", skeleton.shin[0].origin),
        ("shoe_R", skeleton.shoe[1].origin),
        ("paw_L", skeleton.paw[0]),
        ("paw_R", skeleton.paw[1]),
        ("elbow_R", skeleton.elbow()[1]),
        ("arm_root_L", skeleton.arm_root[0]),
        ("tail3", [tx, ty, tz]),
    ]
}

fn fixture() -> Result<Bodies> {
    Ok(serde_json::from_str(&read("body-conformance-v2.json")?)?)
}

#[test]
fn kit_joints_match_in_the_skeleton_the_baker_poses() -> Result {
    let fixture = fixture()?;
    let plush = plush()?;
    let library = poses()?;
    assert!(!fixture.skeleton.is_empty());
    for case in &fixture.skeleton {
        let pose = library.get(&case.pose).ok_or("pose")?;
        let skeleton = plush.skeleton(pose, [case.yaw, case.pitch]);
        for (name, actual) in joints(&skeleton) {
            let want = serde_json::from_value(case.expected.get(name).ok_or(name)?.clone())?;
            close3(actual, want, fixture.tolerance, name);
        }
    }
    Ok(())
}

#[test]
fn kit_distances_and_paint_match_through_the_baked_field() -> Result {
    let fixture = fixture()?;
    assert!(fixture.tolerance <= 1e-5);
    assert!(!fixture.cases.is_empty());
    let (bare, worn) = (plush()?, dressed()?);
    let library = poses()?;
    let tol = fixture.tolerance;
    for case in &fixture.cases {
        let plush = if case.outfit { &worn } else { &bare };
        let pose = library.get(&case.pose).ok_or("pose")?;
        let skeleton = plush.skeleton(pose, [case.yaw, case.pitch]);
        let channels = BodyChannels {
            floats: case.channels.clone(),
            poke_at: case.poke_at,
            look: case.look,
        };
        let figure = Figure::new(plush, &skeleton, &channels);
        let at = Vec3::from(case.point);
        close(figure.distance(at), case.expected.distance, tol, &case.name);
        let [r, g, b, _] = figure.colour(at);
        let (got, want) = (figure.surface(at), &case.expected.surface);
        close3([r, g, b], want.alb, tol, &case.name);
        close3(got.alb, want.alb, tol, &case.name);
        close3(got.emit, want.emit, tol, &case.name);
        for (got, want) in [
            (got.spec, want.spec),
            (got.gloss, want.gloss),
            (got.wrap, want.wrap),
            (got.sheen, want.sheen),
        ] {
            close(got, want, tol, &case.name);
        }
    }
    Ok(())
}
