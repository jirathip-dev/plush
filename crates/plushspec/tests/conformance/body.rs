use super::{assert_close, load_neutral_plush, spec_root};
use plushspec::body::{sherpa, vnoise, worley};
use plushspec::{BodyChannels, Plush, PlushOutfit, PlushRigSkeleton, pose_library};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::error::Error;
use std::fs;

#[derive(Deserialize)]
struct BodyFixture {
    schema_version: u32,
    tolerance: f32,
    noise_tolerance: f32,
    skeleton: Vec<SkeletonCase>,
    cases: Vec<SampleCase>,
    noise: Vec<NoiseCase>,
}

#[derive(Deserialize)]
struct SkeletonCase {
    pose: String,
    yaw: f32,
    pitch: f32,
    expected: BTreeMap<String, serde_json::Value>,
}

#[derive(Deserialize)]
struct SampleCase {
    name: String,
    pose: String,
    yaw: f32,
    pitch: f32,
    outfit: bool,
    channels: BTreeMap<String, f32>,
    poke_at: [f32; 3],
    look: [f32; 2],
    point: [f32; 3],
    expected: Expected,
}

#[derive(Deserialize)]
struct Expected {
    distance: f32,
    part: Option<String>,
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

#[derive(Deserialize)]
struct NoiseCase {
    point: [f32; 3],
    vnoise: f32,
    worley: f32,
    sherpa: f32,
    sherpa_clump: f32,
}

fn load() -> Result<BodyFixture, Box<dyn Error>> {
    let raw = fs::read_to_string(spec_root().join("fixtures/body-conformance-v2.json"))?;
    Ok(serde_json::from_str(&raw)?)
}

fn poses() -> Result<BTreeMap<String, plushspec::PlushRigPose>, Box<dyn Error>> {
    let raw = fs::read_to_string(spec_root().join("fixtures/neutral-poses.poses.json"))?;
    Ok(pose_library(&raw)?)
}

fn close3(a: [f32; 3], b: [f32; 3], tol: f32, label: &str) {
    for (x, y) in a.iter().zip(b) {
        assert_close(*x, y, tol, label);
    }
}

fn joints(sk: &PlushRigSkeleton) -> Vec<(&'static str, [f32; 3])> {
    let t = sk.tail[3];
    vec![
        ("hips", sk.hips.origin),
        ("head", sk.head.origin),
        ("shin_L", sk.shin[0].origin),
        ("shoe_R", sk.shoe[1].origin),
        ("paw_L", sk.paw[0]),
        ("paw_R", sk.paw[1]),
        ("elbow_R", sk.elbow()[1]),
        ("arm_root_L", sk.arm_root[0]),
        ("tail3", [t[0], t[1], t[2]]),
    ]
}

#[test]
fn skeleton_matches_fixture() -> Result<(), Box<dyn Error>> {
    let fixture = load()?;
    let plush = load_neutral_plush()?;
    let library = poses()?;
    for c in &fixture.skeleton {
        let sk = plush.skeleton(library.get(&c.pose).ok_or("pose")?, [c.yaw, c.pitch]);
        for (name, got) in joints(&sk) {
            let want: [f32; 3] = serde_json::from_value(c.expected.get(name).ok_or(name)?.clone())?;
            close3(got, want, fixture.tolerance, name);
        }
        for mark in ["eye", "boot_tip"] {
            let key = format!("{mark}_mark");
            let want: Vec<[f32; 3]> =
                serde_json::from_value(c.expected.get(&key).ok_or(mark)?.clone())?;
            let got = sk.mark(mark);
            assert_eq!(got.len(), want.len());
            for (g, w) in got.iter().zip(want) {
                close3(*g, w, fixture.tolerance, mark);
            }
        }
        let count: usize =
            serde_json::from_value(c.expected.get("point_count").ok_or("count")?.clone())?;
        assert_eq!(sk.points().len(), count);
    }
    Ok(())
}

#[test]
fn body_samples_match_fixture() -> Result<(), Box<dyn Error>> {
    for folder in ["fixtures", "fixtures/v2"] {
        samples_match(folder)?;
    }
    Ok(())
}

fn samples_match(folder: &str) -> Result<(), Box<dyn Error>> {
    let fixture = load()?;
    assert_eq!(fixture.schema_version, 2);
    let read = |name: &str| fs::read_to_string(spec_root().join(folder).join(name));
    let plush = Plush::read(&read("neutral-plush.plush.json")?)?;
    let dressed = plush.wearing(&PlushOutfit::from_json_str(&read(
        "neutral-outfit.outfit.json",
    )?)?)?;
    let library = poses()?;
    let tol = fixture.tolerance;
    for c in &fixture.cases {
        let plush = if c.outfit { &dressed } else { &plush };
        let sk = plush.skeleton(library.get(&c.pose).ok_or("pose")?, [c.yaw, c.pitch]);
        let channels = BodyChannels {
            floats: c.channels.clone(),
            poke_at: c.poke_at,
            look: c.look,
        };
        let s = plush.sample(c.point, &sk, &channels)?;
        assert_close(s.distance, c.expected.distance, tol, &c.name);
        let part = s.part.and_then(|i| plush.materials().get(i)).cloned();
        assert_eq!(part, c.expected.part, "{}", c.name);
        let e = &c.expected.surface;
        close3(s.surface.alb, e.alb, tol, &c.name);
        close3(s.surface.emit, e.emit, tol, &c.name);
        for (got, want) in [
            (s.surface.spec, e.spec),
            (s.surface.gloss, e.gloss),
            (s.surface.wrap, e.wrap),
            (s.surface.sheen, e.sheen),
        ] {
            assert_close(got, want, tol, &c.name);
        }
    }
    Ok(())
}

#[test]
fn noise_matches_fixture() -> Result<(), Box<dyn Error>> {
    let fixture = load()?;
    let tol = fixture.noise_tolerance;
    for c in &fixture.noise {
        assert_close(vnoise(c.point), c.vnoise, tol, "vnoise");
        assert_close(worley(c.point), c.worley, tol, "worley");
        assert_close(sherpa(c.point, false), c.sherpa, tol, "sherpa");
        assert_close(sherpa(c.point, true), c.sherpa_clump, tol, "sherpa clump");
    }
    Ok(())
}

#[test]
fn neutral_head_sits_on_the_body() -> Result<(), Box<dyn Error>> {
    let mut tree: serde_json::Value = serde_json::from_str(&fs::read_to_string(
        spec_root().join("fixtures/neutral-plush.plush.json"),
    )?)?;
    *tree.pointer_mut("/body/parts").ok_or("parts")? = serde_json::json!([
        { "material": "skin", "d": "max(torso, head_all)", "layer": 0.0 }
    ]);
    let plush = Plush::read(&tree.to_string())?;
    let sk = plush.skeleton(&plushspec::PlushRigPose::default(), [0.0, 0.0]);
    let (hips, head) = (sk.hips.origin, sk.head.origin);
    let mut overlap = f32::MAX;
    let mut along = 0.0_f32;
    while along <= 1.0 {
        let mut point = hips;
        for (p, h) in point.iter_mut().zip(head) {
            *p += (h - *p) * along;
        }
        let sample = plush.sample(point, &sk, &BodyChannels::default())?;
        overlap = overlap.min(sample.distance);
        along += 0.01;
    }
    assert!(overlap <= 0.0, "head and torso gap {overlap}");
    Ok(())
}

#[test]
fn bounds_hold_the_bound_points_and_the_outfit_extra_ones() -> Result<(), Box<dyn Error>> {
    let outfit = fs::read_to_string(spec_root().join("fixtures/neutral-outfit.outfit.json"))?;
    let plush = load_neutral_plush()?.wearing(&PlushOutfit::from_json_str(&outfit)?)?;
    let sk = plush.skeleton(&plushspec::PlushRigPose::default(), [0.0, 0.0]);
    let [low, high] = plush.bounds(&sk);
    let mut points = sk.points();
    assert_ne!(points.len(), 0);
    let extra = [[0.6, 0.0, 0.2], [0.6, 0.24, 0.2]];
    assert_eq!(plush.body().bound, extra);
    points.extend(extra);
    let least = points.iter().fold([f32::INFINITY; 3], |m, p| {
        [m[0].min(p[0]), m[1].min(p[1]), m[2].min(p[2])]
    });
    let most = points.iter().fold([f32::NEG_INFINITY; 3], |m, p| {
        [m[0].max(p[0]), m[1].max(p[1]), m[2].max(p[2])]
    });
    assert_eq!([low, high], [least, most]);
    assert!(high[0] >= 0.6, "the outfit's extra points are inside");
    Ok(())
}
