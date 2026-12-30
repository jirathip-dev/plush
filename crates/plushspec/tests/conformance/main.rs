use plushspec::walk::Walker;
use plushspec::{PlushGait, PlushRigSpec};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::error::Error;
use std::fs;
use std::path::PathBuf;

mod ci_toolchain;
mod ci_workflows;
mod cycles;
mod doctests;
mod gaits;
mod gate_paths;
mod kernel_laws;
mod law_losses;
mod law_paths;
mod laws;
mod ledger;
mod mutant_exclusions;
mod mutant_paths;
mod mutant_runs;
mod overlay;
mod property_files;
mod property_gait;
mod property_motion;
mod property_soft;
mod property_walk_feet;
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

#[derive(Clone, Deserialize)]
pub(crate) struct Figure {
    pub(crate) gait: PlushGait,
    pub(crate) rig: PlushRigSpec,
}

impl Figure {
    pub(crate) fn neutral() -> Checked<Self> {
        fixture("neutral-figure.json")
    }

    pub(crate) fn walker(&self, at: [f32; 2], heading: f32) -> Walker {
        Walker::new(&self.rig, self.gait, at, heading)
    }

    pub(crate) fn ankle(&self) -> f32 {
        self.rig.hip_joint[1] + self.rig.knee[1] + self.rig.ankle[1]
    }
}

pub(crate) fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub(crate) fn raw(name: &str) -> Checked<String> {
    here(&format!("spec/fixtures/{name}"))
}

pub(crate) fn fixture<T: DeserializeOwned>(name: &str) -> Checked<T> {
    Ok(serde_json::from_str(&raw(name)?)?)
}

pub(crate) fn tree(name: &str) -> Checked<Value> {
    fixture(name)
}

pub(crate) fn edited(name: &str, edits: &[(&str, Value)]) -> Checked<Value> {
    let mut tree = tree(name)?;
    for (at, value) in edits {
        *tree.pointer_mut(at).ok_or(*at)? = value.clone();
    }
    Ok(tree)
}

pub(crate) fn here(path: &str) -> Checked<String> {
    Ok(fs::read_to_string(repo_root().join(path))?)
}

pub(crate) fn none(found: &[impl AsRef<str>], why: &str) {
    let found: Vec<&str> = found.iter().map(AsRef::as_ref).collect();
    assert!(found.is_empty(), "{why}:\n{}", found.join("\n"));
}

pub(crate) fn along<T: Copy + Default>(axis: usize, x: T) -> [T; 3] {
    std::array::from_fn(|i| if i == axis { x } else { T::default() })
}

pub(crate) type Checked<T = ()> = Result<T, Box<dyn Error>>;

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
