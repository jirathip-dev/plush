mod outfit_v2;
mod plush_v2;
#[cfg(kani)]
mod proofs;
mod scene_v1;

use crate::error::{
    PlushSpecError, SCENE_SCHEMA_VERSION, SUPPORTED_SCHEMA_VERSION, schema_version,
};
use crate::plush::Plush;
use crate::types::{PlushOutfit, SceneSpec};
use serde::Serialize;
use serde_json::Value;

/// The oldest plush and outfit version a reader converts; anything older is refused.
pub const OLDEST_CONVERTED: u32 = 2;
/// The oldest scene version a reader converts; anything older is refused.
pub const OLDEST_SCENE_CONVERTED: u32 = 1;

type Step = fn(&mut Value);

#[expect(
    clippy::as_conversions,
    reason = "the difference of two small version numbers fits any usize, and a const needs `as`"
)]
const STEPS: usize = SUPPORTED_SCHEMA_VERSION.abs_diff(OLDEST_CONVERTED) as usize;
const PLUSH_STEPS: [Step; STEPS] = [plush_v2::step];
const OUTFIT_STEPS: [Step; STEPS] = [outfit_v2::step];
#[expect(
    clippy::as_conversions,
    reason = "the difference of two small version numbers fits any usize, and a const needs `as`"
)]
const SCENE_STEPS: [Step; SCENE_SCHEMA_VERSION.abs_diff(OLDEST_SCENE_CONVERTED) as usize] =
    [scene_v1::step];

/// A file as the current version: its JSON, and the version it was written at (the current one: unchanged).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Converted {
    pub json: String,
    pub from: u32,
}

/// A plush file of any version from `OLDEST_CONVERTED` up, as the current version.
pub fn plush(json: &str) -> Result<Converted, PlushSpecError> {
    let (tree, from) = plush_tree(json)?;
    let read = Plush::from_current(tree.clone())?;
    written(&tree, read.spec(), from)
}

/// An outfit file of any version from `OLDEST_CONVERTED` up, as the current version.
pub fn outfit(json: &str) -> Result<Converted, PlushSpecError> {
    let (tree, from) = outfit_tree(json)?;
    let typed = PlushOutfit::from_current(tree.clone())?;
    written(&tree, &typed, from)
}

/// A scene file of any version from `OLDEST_SCENE_CONVERTED` up, as the current version.
pub fn scene(json: &str) -> Result<Converted, PlushSpecError> {
    let (tree, from) = scene_tree(json)?;
    let typed: SceneSpec = serde_json::from_value(tree.clone())?;
    written(&tree, &typed, from)
}

pub(crate) fn plush_tree(json: &str) -> Result<(Value, u32), PlushSpecError> {
    current(json, OLDEST_CONVERTED, &PLUSH_STEPS)
}

pub(crate) fn outfit_tree(json: &str) -> Result<(Value, u32), PlushSpecError> {
    current(json, OLDEST_CONVERTED, &OUTFIT_STEPS)
}

pub(crate) fn scene_tree(json: &str) -> Result<(Value, u32), PlushSpecError> {
    current(json, OLDEST_SCENE_CONVERTED, &SCENE_STEPS)
}

fn current(json: &str, oldest: u32, steps: &[Step]) -> Result<(Value, u32), PlushSpecError> {
    let from = schema_version(json)?;
    let pending =
        pending(from, oldest, steps).ok_or(PlushSpecError::UnsupportedSchemaVersion(from))?;
    let mut tree: Value = serde_json::from_str(json)?;
    for step in pending {
        step(&mut tree);
    }
    Ok((tree, from))
}

fn pending(from: u32, oldest: u32, steps: &[Step]) -> Option<&[Step]> {
    steps.get(usize::try_from(from.checked_sub(oldest)?).ok()?..)
}

fn written(tree: &Value, typed: &impl Serialize, from: u32) -> Result<Converted, PlushSpecError> {
    known(tree, &serde_json::to_value(typed)?, "")?;
    let json = serde_json::to_string_pretty(typed)?;
    Ok(Converted { json, from })
}

fn known(tree: &Value, kept: &Value, at: &str) -> Result<(), PlushSpecError> {
    match (tree, kept) {
        (Value::Object(given), Value::Object(kept)) => {
            for (key, value) in given {
                let here = format!("{at}/{key}");
                let Some(back) = kept.get(key) else {
                    return Err(PlushSpecError::UnknownKey { at: here });
                };
                known(value, back, &here)?;
            }
            Ok(())
        }
        (Value::Array(given), Value::Array(kept)) => {
            for (i, (value, back)) in given.iter().zip(kept).enumerate() {
                known(value, back, &format!("{at}/{i}"))?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}
