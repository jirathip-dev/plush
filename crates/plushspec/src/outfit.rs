use crate::body::model::PlushBody;
use crate::convert;
use crate::error::PlushSpecError;
use crate::looks;
use serde::{Deserialize, Serialize};

/// Colours an outfit may set: only the shoe colours.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutfitPalette {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shoe_upper: Option<[f32; 3]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shoe_sole: Option<[f32; 3]>,
    #[serde(skip_serializing_if = "Option::is_none")]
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chalk: Option<f32>,
    pub body: PlushBody,
}

impl PlushOutfit {
    /// Decodes an outfit, reading `schema_version` first and converting an older one; refuses any key an outfit may not set.
    pub fn from_json_str(input: &str) -> Result<Self, PlushSpecError> {
        let (tree, _) = convert::outfit_tree(input)?;
        Self::from_current(tree)
    }

    pub(crate) fn from_current(tree: serde_json::Value) -> Result<Self, PlushSpecError> {
        looks::body(&tree)?;
        Ok(serde_json::from_value(tree)?)
    }
}
