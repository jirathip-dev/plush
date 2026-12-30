use super::{Checked, Figure, assert_close, fixture};
use plushspec::rig::{euler, rx, ry, rz};
use plushspec::{Frame, PlushRigPose, PlushRigSkeleton, PlushRigSpec, blend, pose_library};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;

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

fn load() -> Checked<Fixture> {
    let fixture: Fixture = fixture("rig-kernel-conformance-v1.json")?;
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
fn angles_told_together_turn_as_one_axis_after_another() {
    for [x, y, z] in [
        [0.0; 3],
        [30.0, 0.0, -50.0],
        [-170.0, 80.0, 95.0],
        [12.0, -140.0, 7.0],
    ] {
        let [a, b, c] = [x, y, z].map(f32::to_radians);
        let each = Frame::r(rx(a))
            .then(&Frame::r(ry(b)))
            .then(&Frame::r(rz(c)));
        let own = euler(x, y, z);
        let off = own.iter().flatten().zip(each.rotation.iter().flatten());
        let far = off
            .map(|(own, each)| (own - each).abs())
            .fold(0.0, f32::max);
        assert!(far < 1e-6, "{x} {y} {z}: {far}");
    }
}

#[test]
fn every_bone_and_mark_of_a_generic_rig_lands_where_worked_out() -> Checked {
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
fn a_turned_scaled_frame_applies_chains_and_undoes_itself() -> Checked {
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
fn a_blend_moves_every_number_and_switches_the_rest_at_half() -> Checked {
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
fn an_empty_pose_is_the_stand_body_md_2_gives() -> Checked {
    let library = pose_library(r#"{ "stand": {} }"#)?;
    let stand = library.get("stand").ok_or("stand")?;
    assert_eq!(*stand, PlushRigPose::default());
    let written = serde_json::to_value(stand)?;
    let want = json!({ "view": 30.0, "splay": 22.0, "armL": [-52.0, -14.0], "armR": [-52.0, 14.0], "eyes": "open", "tongue": false });
    for (key, value) in want.as_object().ok_or("want")? {
        assert_eq!(written.get(key), Some(value), "{key}");
    }
    Ok(())
}

#[derive(Deserialize)]
struct Joints {
    schema_version: u32,
    tolerance: f32,
    skeleton: Vec<Posed>,
}

#[derive(Deserialize)]
struct Posed {
    pose: String,
    yaw: f32,
    pitch: f32,
    expected: BTreeMap<String, Value>,
}

fn joints(sk: &PlushRigSkeleton) -> [(&'static str, Vec<[f32; 3]>); 11] {
    let [x, y, z, _] = sk.tail[3];
    [
        ("hips", vec![sk.hips.origin]),
        ("head", vec![sk.head.origin]),
        ("shin_L", vec![sk.shin[0].origin]),
        ("shoe_R", vec![sk.shoe[1].origin]),
        ("paw_L", vec![sk.paw[0]]),
        ("paw_R", vec![sk.paw[1]]),
        ("elbow_R", vec![sk.elbow()[1]]),
        ("arm_root_L", vec![sk.arm_root[0]]),
        ("tail3", vec![[x, y, z]]),
        ("eye_mark", sk.mark("eye")),
        ("boot_tip_mark", sk.mark("boot_tip")),
    ]
}

#[test]
fn skeleton_matches_fixture() -> Checked {
    let f: Joints = fixture("rig-conformance-v1.json")?;
    assert_eq!(f.schema_version, 1);
    let rig = Figure::neutral()?.rig;
    let library: BTreeMap<String, PlushRigPose> = fixture("neutral-poses.poses.json")?;
    for c in &f.skeleton {
        let sk = rig.skeleton(library.get(&c.pose).ok_or("pose")?, c.yaw, c.pitch);
        let given = joints(&sk);
        assert_eq!(c.expected.len(), given.len() + 1, "{}", c.pose);
        for (name, got) in given {
            let want = c.expected.get(name).ok_or(name)?;
            let want: Vec<[f32; 3]> = if name.ends_with("_mark") {
                serde_json::from_value(want.clone())?
            } else {
                vec![serde_json::from_value(want.clone())?]
            };
            same(&got, &want, f.tolerance, name);
        }
        let count = c.expected.get("point_count").and_then(Value::as_u64);
        assert_eq!(u64::try_from(sk.points().len()).ok(), count);
    }
    Ok(())
}
