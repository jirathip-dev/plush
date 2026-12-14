mod outfit_v2;
mod plush_v2;

use crate::error::{PlushSpecError, SUPPORTED_SCHEMA_VERSION, schema_version};
use crate::types::{PlushOutfit, PlushSpec};
use serde_json::Value;

/// The oldest plush and outfit version a reader converts; anything older is refused.
pub const OLDEST_CONVERTED: u32 = 2;

type Step = fn(&mut Value);

#[expect(
    clippy::as_conversions,
    reason = "the difference of two small version numbers fits any usize, and a const needs `as`"
)]
const STEPS: usize = (SUPPORTED_SCHEMA_VERSION - OLDEST_CONVERTED) as usize;
const PLUSH_STEPS: [Step; STEPS] = [plush_v2::step];
const OUTFIT_STEPS: [Step; STEPS] = [outfit_v2::step];

/// A file as the current version: its JSON, and the version it was written at (the current one: unchanged).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Converted {
    pub json: String,
    pub from: u32,
}

/// A plush file of any version from `OLDEST_CONVERTED` up, as the current version.
pub fn plush(json: &str) -> Result<Converted, PlushSpecError> {
    let (tree, from) = plush_tree(json)?;
    PlushSpec::from_current(tree.clone())?;
    written(&tree, from)
}

/// An outfit file of any version from `OLDEST_CONVERTED` up, as the current version.
pub fn outfit(json: &str) -> Result<Converted, PlushSpecError> {
    let (tree, from) = outfit_tree(json)?;
    PlushOutfit::from_current(tree.clone())?;
    written(&tree, from)
}

pub(crate) fn plush_tree(json: &str) -> Result<(Value, u32), PlushSpecError> {
    current(json, &PLUSH_STEPS)
}

pub(crate) fn outfit_tree(json: &str) -> Result<(Value, u32), PlushSpecError> {
    current(json, &OUTFIT_STEPS)
}

fn current(json: &str, steps: &[Step]) -> Result<(Value, u32), PlushSpecError> {
    let from = schema_version(json)?;
    let pending = from
        .checked_sub(OLDEST_CONVERTED)
        .and_then(|i| steps.get(usize::try_from(i).ok()?..))
        .ok_or(PlushSpecError::UnsupportedSchemaVersion(from))?;
    let mut tree: Value = serde_json::from_str(json)?;
    for step in pending {
        step(&mut tree);
    }
    Ok((tree, from))
}

fn written(tree: &Value, from: u32) -> Result<Converted, PlushSpecError> {
    let json = serde_json::to_string_pretty(tree)?;
    Ok(Converted { json, from })
}
