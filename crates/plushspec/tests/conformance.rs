use plushspec::{
    LightingInput, Plush, PlushPrimitive, PlushSpecError, SCENE_SCHEMA_VERSION,
    SUPPORTED_SCHEMA_VERSION, SceneSpec, Vec3, evaluate_plush_lighting, evaluate_primitive,
    sample_gait, smin,
};
use serde::Deserialize;
use std::error::Error;
use std::fs;
use std::path::PathBuf;

#[path = "conformance/active_gates.rs"]
mod active_gates;
#[path = "conformance/body.rs"]
mod body;
#[path = "conformance/ci_toolchain.rs"]
mod ci_toolchain;
#[path = "conformance/ci_workflows.rs"]
mod ci_workflows;
#[path = "conformance/compiled.rs"]
mod compiled;
#[path = "conformance/convert.rs"]
mod convert;
#[path = "conformance/convert_edges.rs"]
mod convert_edges;
#[path = "conformance/doctests.rs"]
mod doctests;
#[path = "conformance/gate_paths.rs"]
mod gate_paths;
#[path = "conformance/kernel_laws.rs"]
mod kernel_laws;
#[path = "conformance/kernels.rs"]
mod kernels;
#[path = "conformance/language.rs"]
mod language;
#[path = "conformance/language_edges.rs"]
mod language_edges;
#[path = "conformance/law_paths.rs"]
mod law_paths;
#[path = "conformance/laws.rs"]
mod laws;
#[path = "conformance/ledger.rs"]
mod ledger;
#[path = "conformance/mutant_exclusions.rs"]
mod mutant_exclusions;
#[path = "conformance/mutant_lists.rs"]
mod mutant_lists;
#[path = "conformance/mutant_paths.rs"]
mod mutant_paths;
#[path = "conformance/mutant_runs.rs"]
mod mutant_runs;
#[path = "conformance/overlay.rs"]
mod overlay;
#[path = "conformance/primitive_fields.rs"]
mod primitive_fields;
#[path = "conformance/property_body.rs"]
mod property_body;
#[path = "conformance/property_files.rs"]
mod property_files;
#[path = "conformance/property_motion.rs"]
mod property_motion;
#[path = "conformance/property_soft.rs"]
mod property_soft;
#[path = "conformance/property_walk_feet.rs"]
mod property_walk_feet;
#[path = "conformance/props.rs"]
mod props;
#[path = "conformance/refusals.rs"]
mod refusals;
#[path = "conformance/rig.rs"]
mod rig;
#[path = "conformance/schemas.rs"]
mod schemas;
#[path = "conformance/soft.rs"]
mod soft;
#[path = "conformance/soft_decimals.rs"]
mod soft_decimals;
#[path = "conformance/soft_doors.rs"]
mod soft_doors;
#[path = "conformance/soft_edges.rs"]
mod soft_edges;
#[path = "conformance/soft_ranges.rs"]
mod soft_ranges;
#[path = "conformance/soft_shapes.rs"]
mod soft_shapes;
#[path = "conformance/soft_shares.rs"]
mod soft_shares;
#[path = "conformance/soft_writes.rs"]
mod soft_writes;
#[path = "conformance/toml.rs"]
mod toml;
#[path = "conformance/walk.rs"]
mod walk;
#[path = "conformance/walk_feet.rs"]
mod walk_feet;
#[path = "conformance/walk_kernel.rs"]
mod walk_kernel;
#[path = "conformance/yaml.rs"]
mod yaml;
#[path = "conformance/yaml_flow.rs"]
mod yaml_flow;

#[derive(Deserialize)]
struct ConformanceFixture {
    schema_version: u32,
    tolerance: f32,
    primitives: Vec<PrimitiveCase>,
    smin: Vec<SminCase>,
    lighting: Vec<LightingCase>,
    gait: Vec<GaitCase>,
}

#[derive(Deserialize)]
struct PrimitiveCase {
    name: String,
    shape: PlushPrimitive,
    point: [f32; 3],
    expected_distance: f32,
}

#[derive(Deserialize)]
struct SminCase {
    a: f32,
    b: f32,
    k: f32,
    expected: f32,
}

#[derive(Deserialize)]
struct LightingCase {
    name: String,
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

#[derive(Deserialize)]
struct GaitCase {
    name: String,
    plush_id: String,
    phase: f32,
    speed: f32,
    expected: ExpectedPose,
}

#[derive(Deserialize)]
struct ExpectedPose {
    foot_l_z: f32,
    foot_r_z: f32,
    foot_l_y: f32,
    foot_r_y: f32,
    pelvis_y_offset: f32,
    torso_roll: f32,
    arm_l_swing: f32,
    arm_r_swing: f32,
    ear_bounce: f32,
    tail_yaw: f32,
}

pub(crate) fn spec_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("spec")
}

fn load_fixture() -> Result<ConformanceFixture, Box<dyn Error>> {
    let raw = fs::read_to_string(spec_root().join("fixtures/sdf-conformance-v1.json"))?;
    Ok(serde_json::from_str(&raw)?)
}

pub(crate) fn load_neutral_plush() -> Result<Plush, Box<dyn Error>> {
    let raw = fs::read_to_string(spec_root().join("fixtures/neutral-plush.plush.json"))?;
    Ok(Plush::read(&raw)?)
}

pub(crate) fn assert_close(actual: f32, expected: f32, tol: f32, label: &str) {
    let delta = (actual - expected).abs();
    assert!(
        delta <= tol * expected.abs().max(1.0),
        "{label}: actual={actual} expected={expected} delta={delta} tol={tol}"
    );
}

pub(crate) fn assert_abs_close(actual: f32, expected: f32, tol: f32, label: &str) {
    let delta = (actual - expected).abs();
    assert!(
        delta <= tol,
        "{label}: actual={actual} expected={expected} delta={delta} tol={tol}"
    );
}

#[test]
fn neutral_fixtures_decode_and_reject_unknown_schema() -> Result<(), Box<dyn Error>> {
    let plush = load_neutral_plush()?;
    assert_eq!(plush.spec().id, "neutral-plush");
    assert_eq!(plush.spec().schema_version, SUPPORTED_SCHEMA_VERSION);
    assert_eq!(plush.materials(), ["skin", "eye"]);

    let raw_scene = fs::read_to_string(spec_root().join("fixtures/neutral-scene.scene.json"))?;
    let scene = SceneSpec::from_json_str(&raw_scene)?;
    assert_eq!(scene.id, "neutral-studio");
    assert_eq!(scene.props.first().map(|p| p.prop.as_str()), Some("studio"));
    assert_eq!(scene.schema_version, SCENE_SCHEMA_VERSION);

    let raw_plush = fs::read_to_string(spec_root().join("fixtures/neutral-plush.plush.json"))?;
    let bumped = raw_plush.replace("\"schema_version\": 3", "\"schema_version\": 99");
    let err = Plush::read(&bumped);
    assert!(matches!(
        err,
        Err(PlushSpecError::UnsupportedSchemaVersion(99))
    ));
    Ok(())
}

#[test]
fn primitive_and_smin_conformance() -> Result<(), Box<dyn Error>> {
    let fixture = load_fixture()?;
    assert_eq!(fixture.schema_version, 1);
    let tol = fixture.tolerance;

    for tc in &fixture.primitives {
        let actual = evaluate_primitive(&tc.shape, Vec3::from_array(tc.point));
        assert_close(actual, tc.expected_distance, tol, &tc.name);
    }

    for tc in &fixture.smin {
        let actual = smin(tc.a, tc.b, tc.k);
        assert_close(actual, tc.expected, tol, "smin");
    }
    Ok(())
}

#[test]
fn lighting_conformance() -> Result<(), Box<dyn Error>> {
    let fixture = load_fixture()?;
    let tol = fixture.tolerance;

    for tc in &fixture.lighting {
        let input = LightingInput {
            normal: Vec3::from_array(tc.normal),
            light_dir: Vec3::from_array(tc.light_dir),
            view_dir: Vec3::from_array(tc.view_dir),
            albedo_linear: Vec3::from_array(tc.albedo_linear),
            key_color: Vec3::from_array(tc.key_color),
            ambient_color: Vec3::from_array(tc.ambient_color),
            rim_color: Vec3::from_array(tc.rim_color),
            wrap: tc.wrap,
            rim_strength: tc.rim_strength,
            fuzz: tc.fuzz,
            ao: tc.ao,
        };
        let out = evaluate_plush_lighting(&input);
        assert_close(out.linear.x, tc.expected_linear[0], tol, &tc.name);
        assert_close(out.linear.y, tc.expected_linear[1], tol, &tc.name);
        assert_close(out.linear.z, tc.expected_linear[2], tol, &tc.name);
        assert_close(out.srgb.x, tc.expected_srgb[0], tol, &tc.name);
        assert_close(out.srgb.y, tc.expected_srgb[1], tol, &tc.name);
        assert_close(out.srgb.z, tc.expected_srgb[2], tol, &tc.name);
    }
    Ok(())
}

#[test]
fn gait_conformance() -> Result<(), Box<dyn Error>> {
    let fixture = load_fixture()?;
    let plush = load_neutral_plush()?;
    let tol = fixture.tolerance;

    for tc in &fixture.gait {
        assert_eq!(plush.spec().id, tc.plush_id);
        let pose = sample_gait(&plush.spec().gait, tc.phase, tc.speed);
        assert_close(pose.foot_l_z, tc.expected.foot_l_z, tol, &tc.name);
        assert_close(pose.foot_r_z, tc.expected.foot_r_z, tol, &tc.name);
        assert_close(pose.foot_l_y, tc.expected.foot_l_y, tol, &tc.name);
        assert_close(pose.foot_r_y, tc.expected.foot_r_y, tol, &tc.name);
        assert_close(
            pose.pelvis_y_offset,
            tc.expected.pelvis_y_offset,
            tol,
            &tc.name,
        );
        assert_close(pose.torso_roll, tc.expected.torso_roll, tol, &tc.name);
        assert_close(pose.arm_l_swing, tc.expected.arm_l_swing, tol, &tc.name);
        assert_close(pose.arm_r_swing, tc.expected.arm_r_swing, tol, &tc.name);
        assert_close(pose.ear_bounce, tc.expected.ear_bounce, tol, &tc.name);
        assert_close(pose.tail_yaw, tc.expected.tail_yaw, tol, &tc.name);
    }
    Ok(())
}
