mod builtins;
mod code;
pub mod expr;
mod inputs;
pub mod ir;
mod lower;
pub(crate) mod math;
pub mod model;
mod noise;
pub mod posed;
mod program;
pub mod resolve;
pub mod sample;
pub mod typing;
mod value;

use core::fmt;

pub use noise::{hash1, hash3, sherpa, vnoise, worley};
pub use value::Value;

/// Why a body could not be read or evaluated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BodyError {
    Syntax(String),
    UnknownName(String),
    UnknownFunction(String),
    Type(String),
}

impl fmt::Display for BodyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax(s) => write!(f, "syntax: {s}"),
            Self::UnknownName(s) => write!(f, "unknown name: {s}"),
            Self::UnknownFunction(s) => write!(f, "unknown function: {s}"),
            Self::Type(s) => write!(f, "type: {s}"),
        }
    }
}

impl std::error::Error for BodyError {}
