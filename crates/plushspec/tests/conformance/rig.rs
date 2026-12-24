use super::{assert_close, load_neutral_plush, spec_root};
use plushspec::rig::euler;
use plushspec::{Frame, PlushRigPose, PlushRigSkeleton, PlushRigSpec, blend, pose_library};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::error::Error;
use std::fs;

#[derive(Deserialize)]
struct Fixture {
    schema_version: u32,
    tolerance: f32,
    probe: [f32; 3],
    rig: PlushRigSpec,
    cases: Vec<Case>,
    turns: Vec<Turn>,
}

#[derive(Deserialize)]
struct Case {
    pose: PlushRigPose,
    yaw: f32,
    pitch: f32,
    frames: BTreeMap<String, Vec<[f32; 3]>>,
    marks: BTreeMap<String, Vec<[f32; 3]>>,
}

#[derive(Deserialize)]
struct Turn {
    euler: [f32; 3],
    origin: [f32; 3],
    s: f32,
    point: [f32; 3],
    applied: [f32; 3],
}

fn load() -> Result<Fixture, Box<dyn Error>> {
    let raw = fs::read_to_string(spec_root().join("fixtures/rig-kernel-conformance-v1.json"))?;
    let fixture: Fixture = serde_json::from_str(&raw)?;
    assert_eq!(fixture.schema_version, 1);
    Ok(fixture)
}

fn same(got: &[[f32; 3]], want: &[[f32; 3]], tol: f32, at: &str) {
    assert_eq!(got.len(), want.len(), "{at}");
    for (g, w) in got.iter().flatten().zip(want.iter().flatten()) {
        assert_close(*g, *w, tol, at);
    }
}

fn bone(sk: &PlushRigSkeleton, name: &str) -> Vec<Frame> {
    match name {
        "hips" => vec![sk.hips],
        "head" => vec![sk.head],
        "arm" => sk.arm.to_vec(),
        "fore" => sk.fore.to_vec(),
        "leg" => sk.leg.to_vec(),
        "shin" => sk.shin.to_vec(),
        "shoe" => sk.shoe.to_vec(),
        _ => Vec::new(),
    }
}

#[test]
fn every_bone_and_mark_of_a_generic_rig_lands_where_worked_out() -> Result<(), Box<dyn Error>> {
    let f = load()?;
    for c in &f.cases {
        let sk = f.rig.skeleton(&c.pose, c.yaw, c.pitch);
        for (name, want) in &c.frames {
            let got: Vec<_> = bone(&sk, name).iter().map(|b| b.apply(f.probe)).collect();
            same(&got, want, f.tolerance, name);
        }
        for (name, want) in &c.marks {
            same(&sk.mark(name), want, f.tolerance, name);
        }
        let bound: Vec<_> = f.rig.bound.iter().flat_map(|n| sk.mark(n)).collect();
        assert_eq!(sk.points(), bound);
        assert_eq!(sk.mark("no such mark"), Vec::<[f32; 3]>::new());
        let radii = sk.tail.map(|t| t[3]);
        assert_eq!(radii, f.rig.tail.map(|t| t[3]));
    }
    Ok(())
}

#[test]
fn a_turned_scaled_frame_applies_chains_and_undoes_itself() -> Result<(), Box<dyn Error>> {
    let f = load()?;
    let frames: Vec<Frame> = f
        .turns
        .iter()
        .map(|t| Frame {
            rotation: euler(t.euler[0], t.euler[1], t.euler[2]),
            origin: t.origin,
            s: t.s,
        })
        .collect();
    for (frame, t) in frames.iter().zip(&f.turns) {
        same(&[frame.apply(t.point)], &[t.applied], f.tolerance, "apply");
        same(&[frame.local(t.applied)], &[t.point], f.tolerance, "local");
        for next in &frames {
            let chained = frame.then(next);
            let want = frame.apply(next.apply(t.point));
            same(&[chained.apply(t.point)], &[want], f.tolerance, "then");
            same(&[chained.local(want)], &[t.point], f.tolerance, "back");
        }
    }
    Ok(())
}

fn numbers(v: &Value) -> Vec<f64> {
    match v {
        Value::Array(list) => list.iter().flat_map(numbers).collect(),
        _ => v.as_f64().into_iter().collect(),
    }
}

#[test]
fn a_blend_moves_every_number_and_switches_the_rest_at_half() -> Result<(), Box<dyn Error>> {
    let f = load()?;
    let [first, second] = f.cases.as_slice() else {
        return Err("two poses".into());
    };
    let mut b = second.pose.clone();
    b.eyes = "shut".into();
    for t in [0.25_f32, 0.5, 0.75] {
        let mixed = blend(&first.pose, &b, t);
        let [from, to, got] = [&first.pose, &b, &mixed].map(serde_json::to_value);
        let (from, to, got) = (from?, to?, got?);
        for (key, value) in got.as_object().ok_or("pose")? {
            let at = |v: &Value| v.get(key).map(numbers).unwrap_or_default();
            for ((x, y), g) in at(&from).into_iter().zip(at(&to)).zip(numbers(value)) {
                let want = x + (y - x) * f64::from(t);
                assert!((g - want).abs() < 1e-4, "{key} at {t}: {g} not {want}");
            }
        }
        let nearer = if t < 0.5 { &first.pose } else { &b };
        assert_eq!((&mixed.eyes, mixed.lie), (&nearer.eyes, nearer.lie));
    }
    Ok(())
}

#[test]
fn an_empty_pose_is_the_stand_body_md_2_gives() -> Result<(), Box<dyn Error>> {
    let library = pose_library(r#"{ "stand": {} }"#)?;
    let stand = library.get("stand").ok_or("stand")?;
    assert_eq!(*stand, PlushRigPose::default());
    let written = serde_json::to_value(stand)?;
    let want = json!({ "view": 30.0, "splay": 22.0, "armL": [-52.0, -14.0], "armR": [-52.0, 14.0], "eyes": "open", "tongue": false });
    for (key, value) in want.as_object().ok_or("want")? {
        assert_eq!(written.get(key), Some(value), "{key}");
    }
    let plush = load_neutral_plush()?;
    let sk = plush.skeleton(stand, [0.0; 2]);
    assert_ne!(plush.bounds(&sk), [[0.0; 3]; 2]);
    Ok(())
}
