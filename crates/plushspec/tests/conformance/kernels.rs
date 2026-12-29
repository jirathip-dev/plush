use super::{Checked, assert_close, fixture, tree};
use plushspec::body::{hash1, hash3, sherpa, vnoise, worley};
use plushspec::{
    BodyChannels, GaitPose, LightingInput, Plush, PlushGait, PlushPrimitive, PlushRigPose,
    PlushRigSkeleton, PlushSpecError, Vec3, evaluate_plush_lighting, evaluate_primitive,
    sample_gait, smin,
};
use serde::Deserialize;
use serde_json::json;
use std::collections::BTreeMap;

#[derive(Deserialize)]
struct Fixture {
    schema_version: u32,
    tolerance: f32,
    noise_tolerance: f32,
    expressions: Vec<Expression>,
    noise: Vec<Noise>,
    gait: Vec<GaitCase>,
    primitives: Vec<Primitive>,
    lighting: Vec<Lighting>,
}

#[derive(Deserialize)]
struct Expression {
    expr: String,
    #[serde(default)]
    eye_kind: f32,
    #[serde(default)]
    blink: f32,
    #[serde(default)]
    look: [f32; 2],
    expected: Vec<f32>,
}

#[derive(Deserialize)]
struct Noise {
    point: [f32; 3],
    cell: [f32; 3],
    hash1: f32,
    hash3: [f32; 3],
    vnoise: f32,
    worley: f32,
    sherpa: f32,
    sherpa_clump: f32,
}

#[derive(Deserialize)]
struct GaitCase {
    #[serde(rename = "gait")]
    given: PlushGait,
    phase: f32,
    speed: f32,
    expected: BTreeMap<String, f32>,
}

#[derive(Deserialize)]
struct Primitive {
    shape: PlushPrimitive,
    point: [f32; 3],
    expected: f32,
}

#[derive(Deserialize)]
pub(crate) struct Lighting {
    pub(crate) name: Option<String>,
    normal: [f32; 3],
    light_dir: [f32; 3],
    view_dir: [f32; 3],
    albedo_linear: [f32; 3],
    key_color: [f32; 3],
    ambient_color: [f32; 3],
    rim_color: [f32; 3],
    wrap: f32,
    rim_strength: f32,
    fuzz: f32,
    ao: f32,
    expected_linear: [f32; 3],
    expected_srgb: [f32; 3],
}

impl Lighting {
    pub(crate) fn assert_matches(&self, tol: f32, at: &str) {
        let got = evaluate_plush_lighting(&LightingInput {
            normal: Vec3::from_array(self.normal),
            light_dir: Vec3::from_array(self.light_dir),
            view_dir: Vec3::from_array(self.view_dir),
            albedo_linear: Vec3::from_array(self.albedo_linear),
            key_color: Vec3::from_array(self.key_color),
            ambient_color: Vec3::from_array(self.ambient_color),
            rim_color: Vec3::from_array(self.rim_color),
            wrap: self.wrap,
            rim_strength: self.rim_strength,
            fuzz: self.fuzz,
            ao: self.ao,
        });
        let want = [self.expected_linear, self.expected_srgb];
        for (got, want) in [got.linear, got.srgb].into_iter().zip(want) {
            for (g, w) in <[f32; 3]>::from(got).into_iter().zip(want) {
                assert_close(g, w, tol, at);
            }
        }
    }
}

fn load() -> Checked<Fixture> {
    let fixture: Fixture = fixture("kernel-conformance-v1.json")?;
    assert_eq!(fixture.schema_version, 1);
    Ok(fixture)
}

pub(crate) fn emitting(emit: &str) -> Checked<Plush> {
    let mut tree = tree("neutral-plush.plush.json")?;
    let zero = "vec3(0.0, 0.0, 0.0)";
    let base = json!({ "alb": zero, "spec": "0.0", "gloss": "0.0", "wrap": "0.0", "sheen": "0.0", "emit": emit });
    *tree.get_mut("body").ok_or("body")? = json!({
        "parts": [{ "material": "m", "d": "0.0", "layer": 0.0 }],
        "materials": ["m"],
        "paint": { "m": { "base": base } },
    });
    let read: Result<Plush, PlushSpecError> = Plush::read(&tree.to_string());
    Ok(read?)
}

fn worked_out(c: &Expression) -> Checked<[f32; 3]> {
    let expr = &c.expr;
    let plush = emitting(&match c.expected.len() {
        1 => format!("vec3({expr}, 0.0, 0.0)"),
        2 => format!("vec3({expr}, 0.0)"),
        _ => expr.clone(),
    })?;
    let mut channels = BodyChannels {
        look: c.look,
        ..BodyChannels::default()
    };
    channels.floats.insert("eye_kind".into(), c.eye_kind);
    channels.floats.insert("blink".into(), c.blink);
    let sk = plush.skeleton(&PlushRigPose::default(), [0.0; 2]);
    Ok(plush.sample([0.0; 3], &sk, &channels)?.surface.emit)
}

#[test]
fn every_operator_and_function_gives_its_worked_out_value() -> Checked {
    let fixture = load()?;
    for c in &fixture.expressions {
        let got = worked_out(c).map_err(|e| format!("{}: {e}", c.expr))?;
        let at = format!("{} (eye {}, blink {})", c.expr, c.eye_kind, c.blink);
        for (i, g) in got.into_iter().enumerate() {
            let want = c.expected.get(i).copied().unwrap_or(0.0);
            assert_close(g, want, fixture.tolerance, &at);
        }
    }
    Ok(())
}

#[test]
fn hashes_and_noise_match_at_generic_points() -> Checked {
    let fixture = load()?;
    let tol = fixture.noise_tolerance;
    for c in &fixture.noise {
        let at = format!("{:?}", c.point);
        assert_close(hash1(c.point), c.hash1, tol, &at);
        for (g, w) in hash3(c.cell).into_iter().zip(c.hash3) {
            assert_close(g, w, tol, &at);
        }
        assert_close(vnoise(c.point), c.vnoise, tol, &at);
        assert_close(worley(c.point), c.worley, tol, &at);
        assert_close(sherpa(c.point, false), c.sherpa, tol, &at);
        assert_close(sherpa(c.point, true), c.sherpa_clump, tol, &at);
    }
    Ok(())
}

#[test]
fn a_body_reads_the_same_noise_a_host_does() -> Checked {
    let sk = PlushRigSkeleton::default();
    for c in load()?.noise {
        for (fleece, clump) in [("1.0 < 2.0", true), ("2.0 < 1.0", false)] {
            let plush = emitting(&format!("vec3(vnoise(p), worley(p), sherpa(p, {fleece}))"))?;
            let got = plush.sample(c.point, &sk, &BodyChannels::default())?;
            let want = [vnoise(c.point), worley(c.point), sherpa(c.point, clump)];
            assert_eq!(got.surface.emit, want, "{:?}", c.point);
        }
    }
    Ok(())
}

pub(crate) fn assert_gait(
    p: &GaitPose,
    expected: &BTreeMap<String, f32>,
    tol: f32,
    at: &str,
) -> Checked {
    let got = [
        ("foot_l_z", p.foot_l_z),
        ("foot_r_z", p.foot_r_z),
        ("foot_l_y", p.foot_l_y),
        ("foot_r_y", p.foot_r_y),
        ("pelvis_y_offset", p.pelvis_y_offset),
        ("torso_roll", p.torso_roll),
        ("arm_l_swing", p.arm_l_swing),
        ("arm_r_swing", p.arm_r_swing),
        ("ear_bounce", p.ear_bounce),
        ("tail_yaw", p.tail_yaw),
    ];
    assert_eq!(got.len(), expected.len(), "{at}");
    for (name, g) in got {
        let want = expected.get(name).ok_or(name)?;
        assert_close(g, *want, tol, &format!("{at}: {name}"));
    }
    Ok(())
}

#[test]
fn gaits_with_every_term_on_match() -> Checked {
    let fixture = load()?;
    for c in &fixture.gait {
        let p = sample_gait(&c.given, c.phase, c.speed);
        assert_gait(&p, &c.expected, fixture.tolerance, "gait")?;
    }
    Ok(())
}

#[test]
fn primitives_match_off_every_axis() -> Checked {
    let fixture = load()?;
    for c in &fixture.primitives {
        c.shape.validate()?;
        let got = evaluate_primitive(&c.shape, Vec3::from_array(c.point));
        let at = format!("{:?} at {:?}", c.shape, c.point);
        assert_close(got, c.expected, fixture.tolerance, &at);
    }
    Ok(())
}

#[test]
fn a_smooth_union_without_a_width_is_the_smaller_distance() {
    for (a, b) in [(0.4, 0.4), (0.3, 0.7), (0.7, 0.3)] {
        for k in [0.0, -0.1] {
            assert_close(smin(a, b, k), f32::min(a, b), 0.0, "smin");
        }
    }
}

#[test]
fn a_smooth_union_past_its_width_is_the_smaller_distance_at_any_range() {
    for near in [0.1, -0.1, 0.0] {
        for far in [0.5, 1_000.0, 1e4, 1e9] {
            for k in [0.05, 0.3] {
                assert_close(smin(near, far, k), near, 0.0, "smin(near, far)");
                assert_close(smin(far, near, k), near, 0.0, "smin(far, near)");
            }
        }
    }
}

#[test]
fn lighting_matches_with_every_term_on() -> Checked {
    let fixture = load()?;
    for (i, c) in fixture.lighting.iter().enumerate() {
        c.assert_matches(fixture.tolerance, &format!("light {i}"));
    }
    Ok(())
}
