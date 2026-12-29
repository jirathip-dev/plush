mod articulation;
mod bake;
mod cache;
mod clearance;
#[cfg(not(target_family = "wasm"))]
#[path = "../../../plushspec/tests/conformance/cycles.rs"]
mod cycles;
mod face;
mod gesture;
mod library;
mod loadout;
mod marks;
mod motion;
mod parity;
mod parts;
mod portrait;
#[cfg(not(target_family = "wasm"))]
mod property_fraction;
mod reaction;
mod reference;
mod species;
mod talk;

use std::collections::BTreeMap;
use std::error::Error;
use std::path::PathBuf;

use plush_loom::{Face, Look};
use plushspec::{Plush, PlushOutfit, PlushRigPose, pose_library};

type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

fn faced(face: Face) -> Look {
    Look {
        face,
        ..Look::default()
    }
}

fn read(name: &str) -> Result<String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../spec/fixtures");
    Ok(std::fs::read_to_string(root.join(name))?)
}

fn plush() -> Result<Plush> {
    Ok(Plush::read(&read("neutral-plush.plush.json")?)?)
}

fn dressed() -> Result<Plush> {
    let outfit = PlushOutfit::from_json_str(&read("neutral-outfit.outfit.json")?)?;
    Ok(plush()?.wearing(&outfit)?)
}

fn poses() -> Result<BTreeMap<String, PlushRigPose>> {
    Ok(pose_library(&read("neutral-poses.poses.json")?)?)
}

fn pose(name: &str) -> Result<PlushRigPose> {
    poses()?
        .remove(name)
        .ok_or_else(|| format!("no pose {name}").into())
}
