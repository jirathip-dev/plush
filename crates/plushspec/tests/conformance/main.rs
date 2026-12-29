use kernels::{Lighting, assert_gait};
use plushspec::{
    Plush, PlushPrimitive, PlushSpecError, SCENE_SCHEMA_VERSION, SUPPORTED_SCHEMA_VERSION,
    SceneSpec, Vec3, evaluate_primitive, sample_gait, smin,
};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::PathBuf;

mod active_gates;
mod body;
mod ci_toolchain;
mod ci_workflows;
mod compiled;
mod convert;
mod convert_edges;
mod cycles;
mod doctests;
mod gate_paths;
mod kernel_laws;
mod kernels;
mod language;
mod language_edges;
mod law_lists;
mod law_losses;
mod law_paths;
mod laws;
mod ledger;
mod mutant_exclusions;
mod mutant_lists;
mod mutant_paths;
mod mutant_runs;
mod overlay;
mod primitive_fields;
mod property_body;
mod property_files;
mod property_gait;
mod property_motion;
mod property_soft;
mod property_walk_feet;
mod props;
mod refusals;
mod rig;
mod runnable;
mod schemas;
mod soft;
mod soft_decimals;
mod soft_doors;
mod soft_edges;
mod soft_ranges;
mod soft_shapes;
mod soft_shares;
mod soft_writes;
mod target_modules;
mod toml;
mod walk;
mod walk_feet;
mod walk_fixture;
mod walk_grounds;
mod walk_kernel;
mod walk_noise;
mod yaml;
mod yaml_flow;

#[derive(Deserialize)]
struct ConformanceFixture {
    schema_version: u32,
    tolerance: f32,
    primitives: Vec<PrimitiveCase>,
    smin: Vec<SminCase>,
    lighting: Vec<Lighting>,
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
struct GaitCase {
    name: String,
    plush_id: String,
    phase: f32,
    speed: f32,
    expected: BTreeMap<String, f32>,
}

pub(crate) fn spec_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("spec")
}

pub(crate) fn raw(name: &str) -> Result<String, Box<dyn Error>> {
    Ok(fs::read_to_string(spec_root().join("fixtures").join(name))?)
}

pub(crate) fn fixture<T: DeserializeOwned>(name: &str) -> Result<T, Box<dyn Error>> {
    Ok(serde_json::from_str(&raw(name)?)?)
}

pub(crate) fn tree(name: &str) -> Result<Value, Box<dyn Error>> {
    fixture(name)
}

pub(crate) fn edited(name: &str, edits: &[(&str, Value)]) -> Result<Value, Box<dyn Error>> {
    let mut tree = tree(name)?;
    for (at, value) in edits {
        *tree.pointer_mut(at).ok_or(*at)? = value.clone();
    }
    Ok(tree)
}

pub(crate) fn along<T: Copy + Default>(axis: usize, x: T) -> [T; 3] {
    std::array::from_fn(|i| if i == axis { x } else { T::default() })
}

pub(crate) type Checked<T = ()> = Result<T, Box<dyn Error>>;

fn load_fixture() -> Result<ConformanceFixture, Box<dyn Error>> {
    fixture("sdf-conformance-v1.json")
}

pub(crate) fn load_neutral_plush() -> Result<Plush, Box<dyn Error>> {
    Ok(Plush::read(&raw("neutral-plush.plush.json")?)?)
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

    let scene = SceneSpec::from_json_str(&raw("neutral-scene.scene.json")?)?;
    assert_eq!(scene.id, "neutral-studio");
    assert_eq!(scene.props.first().map(|p| p.prop.as_str()), Some("studio"));
    assert_eq!(scene.schema_version, SCENE_SCHEMA_VERSION);

    let bumped =
        raw("neutral-plush.plush.json")?.replace("\"schema_version\": 3", "\"schema_version\": 99");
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
    for tc in &fixture.lighting {
        tc.assert_matches(fixture.tolerance, tc.name.as_deref().ok_or("name")?);
    }
    Ok(())
}

#[test]
fn gait_conformance() -> Result<(), Box<dyn Error>> {
    let fixture = load_fixture()?;
    let plush = load_neutral_plush()?;
    for tc in &fixture.gait {
        assert_eq!(plush.spec().id, tc.plush_id);
        let pose = sample_gait(&plush.spec().gait, tc.phase, tc.speed);
        assert_gait(&pose, &tc.expected, fixture.tolerance, &tc.name)?;
    }
    Ok(())
}
