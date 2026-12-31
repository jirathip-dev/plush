mod arms;
mod articulation;
mod clearance;
mod face;
mod gesture;
mod library;
mod marks;
mod motion;
mod portrait;
mod reference;
mod talk;
mod turning;

use std::collections::BTreeMap;
use std::error::Error;
use std::path::PathBuf;

use plushspec::{PlushGait, PlushRigPose, PlushRigSpec, pose_library};
use serde::Deserialize;

type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

fn read(name: &str) -> Result<String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../spec/fixtures");
    Ok(std::fs::read_to_string(root.join(name))?)
}

#[derive(Deserialize)]
struct Figure {
    gait: PlushGait,
    rig: PlushRigSpec,
}

fn figure() -> Result<Figure> {
    Ok(serde_json::from_str(&read("neutral-figure.json")?)?)
}

fn poses() -> Result<BTreeMap<String, PlushRigPose>> {
    Ok(pose_library(&read("neutral-poses.poses.json")?)?)
}

fn pose(name: &str) -> Result<PlushRigPose> {
    poses()?
        .remove(name)
        .ok_or_else(|| format!("no pose {name}").into())
}
