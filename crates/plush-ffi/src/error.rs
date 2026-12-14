use plush_msl::MetalError;
use plush_wgsl::PropMissing;
use plushspec::{BodyError, PlushSpecError};
use std::fmt;

/// Why a call into the core was refused.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Error)]
pub enum PlushError {
    UnsupportedSchemaVersion { found: u32 },
    Json { why: String },
    Look { what: String },
    Body { why: String },
    Shader { why: String },
    PropMissing { id: String },
}

impl fmt::Display for PlushError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedSchemaVersion { found } => {
                write!(f, "unsupported schema version: {found}")
            }
            Self::Json { why } | Self::Body { why } | Self::Shader { why } => f.write_str(why),
            Self::Look { what } => f.write_str(what),
            Self::PropMissing { id } => {
                write!(f, "the scene places prop `{id}`, which was not given")
            }
        }
    }
}

impl std::error::Error for PlushError {}

impl From<PlushSpecError> for PlushError {
    fn from(e: PlushSpecError) -> Self {
        match e {
            PlushSpecError::UnsupportedSchemaVersion(found) => {
                Self::UnsupportedSchemaVersion { found }
            }
            PlushSpecError::LookNotWritten { .. } | PlushSpecError::OutfitMaterialTaken { .. } => {
                Self::Look {
                    what: e.to_string(),
                }
            }
            PlushSpecError::Body(body) => body.into(),
            PlushSpecError::MissingPrimitiveField { .. }
            | PlushSpecError::UnknownKey { .. }
            | PlushSpecError::Json(_) => Self::Json { why: e.to_string() },
        }
    }
}

impl From<BodyError> for PlushError {
    fn from(e: BodyError) -> Self {
        Self::Body { why: e.to_string() }
    }
}

impl From<serde_json::Error> for PlushError {
    fn from(e: serde_json::Error) -> Self {
        Self::Json { why: e.to_string() }
    }
}

impl From<MetalError> for PlushError {
    fn from(e: MetalError) -> Self {
        Self::Shader { why: e.why }
    }
}

impl From<PropMissing> for PlushError {
    fn from(e: PropMissing) -> Self {
        Self::PropMissing { id: e.id }
    }
}
