use core::fmt;
use serde::Deserialize;

/// The soft motion schema version this crate reads. It is the first, so nothing older is converted.
pub const MOTION_SCHEMA_VERSION: u32 = 1;

#[derive(Deserialize)]
struct VersionHeader {
    schema_version: u32,
}

#[derive(Debug)]
pub enum PlushSpecError {
    UnsupportedSchemaVersion(u32),
    MotionNotSound { at: String },
    Json(serde_json::Error),
}

impl fmt::Display for PlushSpecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedSchemaVersion(v) => write!(f, "unsupported schema version: {v}"),
            Self::MotionNotSound { at } => write!(f, "a soft motion is not sound: {at}"),
            Self::Json(err) => write!(f, "json decode error: {err}"),
        }
    }
}

impl std::error::Error for PlushSpecError {}

impl From<serde_json::Error> for PlushSpecError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}

pub(crate) fn check_schema_version(input: &str, supported: u32) -> Result<(), PlushSpecError> {
    let VersionHeader { schema_version } = serde_json::from_str(input)?;
    if schema_version != supported {
        return Err(PlushSpecError::UnsupportedSchemaVersion(schema_version));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    mod property_error;
}
