use super::{Checked, assert_close, edited, fixture, load_neutral_plush, raw};
use plushspec::body::{sherpa, vnoise, worley};
use plushspec::{BodyChannels, Plush, PlushOutfit, PlushRigSkeleton, pose_library};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;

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
    expected: BTreeMap<String, Value>,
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
pub(super) struct Expected {
    pub(super) distance: f32,
    pub(super) part: Option<String>,
    pub(super) surface: Surface,
}

#[derive(Deserialize)]
pub(super) struct Surface {
    alb: [f32; 3],
    spec: f32,
    gloss: f32,
    wrap: f32,
    sheen: f32,
    emit: [f32; 3],
}

impl Surface {
    pub(super) fn assert_matches(&self, got: &plushspec::Surface, tol: f32, at: &str) {
        close3(got.alb, self.alb, tol, at);
        close3(got.emit, self.emit, tol, at);
        for (got, want) in [
            (got.spec, self.spec),
            (got.gloss, self.gloss),
            (got.wrap, self.wrap),
            (got.sheen, self.sheen),
        ] {
            assert_close(got, want, tol, at);
        }
    }
}

#[derive(Deserialize)]
struct NoiseCase {
    point: [f32; 3],
    vnoise: f32,
    worley: f32,
    sherpa: f32,
    sherpa_clump: f32,
}

fn load() -> Checked<BodyFixture> {
    fixture("body-conformance-v2.json")
}

fn poses() -> Checked<BTreeMap<String, plushspec::PlushRigPose>> {
    Ok(pose_library(&raw("neutral-poses.poses.json")?)?)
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
fn skeleton_matches_fixture() -> Checked {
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
fn body_samples_match_fixture() -> Checked {
    for folder in ["", "v2/"] {
        samples_match(folder)?;
    }
    Ok(())
}

fn samples_match(folder: &str) -> Checked {
    let fixture = load()?;
    assert_eq!(fixture.schema_version, 2);
    let read = |name: &str| raw(&format!("{folder}{name}"));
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
        let want = &c.expected.surface;
        want.assert_matches(&s.surface, tol, &c.name);
    }
    Ok(())
}

#[test]
fn noise_matches_fixture() -> Checked {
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
fn neutral_head_sits_on_the_body() -> Checked {
    let part = json!([{ "material": "skin", "d": "max(torso, head_all)", "layer": 0.0 }]);
    let tree = edited("neutral-plush.plush.json", &[("/body/parts", part)])?;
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
fn bounds_hold_the_bound_points_and_the_outfit_extra_ones() -> Checked {
    let outfit = raw("neutral-outfit.outfit.json")?;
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
