use crate::body::model::PlushBody;
use crate::error::{PlushSpecError, SUPPORTED_SCHEMA_VERSION, check_schema_version};
use serde::{Deserialize, Serialize};

/// Colours an outfit may set: only the shoe colours.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutfitPalette {
    pub shoe_upper: Option<[f32; 3]>,
    pub shoe_sole: Option<[f32; 3]>,
    pub shoe_accent: Option<[f32; 3]>,
}

/// Wearables for any plush (BODY.md §5): a body fragment, shoe colours and chalk.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlushOutfit {
    pub schema_version: u32,
    pub id: String,
    pub display_name: String,
    pub palette: OutfitPalette,
    #[serde(default)]
    pub chalk: Option<f32>,
    pub body: PlushBody,
}

impl PlushOutfit {
    /// Decodes an outfit, checking `schema_version` first and refusing any key an outfit may not set.
    pub fn from_json_str(input: &str) -> Result<Self, PlushSpecError> {
        check_schema_version(input, SUPPORTED_SCHEMA_VERSION)?;
        Ok(serde_json::from_str(input)?)
    }
}
