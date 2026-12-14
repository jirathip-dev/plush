use naga::back::msl;
use naga::valid::{Capabilities, ValidationFlags, Validator};
use std::fmt;

/// Why a WGSL text did not become Metal source: naga's message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetalError {
    pub why: String,
}

impl fmt::Display for MetalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.why)
    }
}

impl std::error::Error for MetalError {}

/// The Metal source of a WGSL text, each function and struct under its own name.
pub fn metal(wgsl: &str) -> Result<String, MetalError> {
    let why = |why: String| MetalError { why };
    let module = naga::front::wgsl::parse_str(wgsl).map_err(|e| why(e.emit_to_string(wgsl)))?;
    let info = Validator::new(ValidationFlags::all(), Capabilities::all())
        .validate(&module)
        .map_err(|e| why(e.emit_to_string(wgsl)))?;
    let options = msl::Options::default();
    let (text, _) = msl::write_string(&module, &info, &options, &msl::PipelineOptions::default())
        .map_err(|e| why(e.to_string()))?;
    Ok(text)
}
