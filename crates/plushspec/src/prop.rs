use crate::body::math::bounding_box;
use crate::body::model::PlushBody;
use crate::body::posed::PosedBody;
use crate::body::resolve::ResolvedBody;
use crate::body::sample::BodySample;
use crate::body::{BodyError, Value};
use crate::error::{PlushSpecError, SUPPORTED_SCHEMA_VERSION, check_schema_version};
use crate::looks;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct PropSpec {
    #[serde(rename = "schema_version")]
    _version: u32,
    id: String,
    #[serde(rename = "display_name")]
    _display_name: String,
    body: PlushBody,
}

/// A prop read, checked and resolved: a body and its paint on one space, with no rig (shapes §13).
#[derive(Debug, Clone, PartialEq)]
pub struct Prop {
    id: String,
    body: ResolvedBody,
}

impl Prop {
    /// Reads a prop file: version 3 only, its four keys alone, every look written out, its body typed.
    pub fn read(json: &str) -> Result<Self, PlushSpecError> {
        check_schema_version(json, SUPPORTED_SCHEMA_VERSION)?;
        let tree: serde_json::Value = serde_json::from_str(json)?;
        let spec: PropSpec = serde_json::from_value(tree.clone())?;
        looks::prop(&tree)?;
        let body = ResolvedBody::prop(&spec.body)?;
        Ok(Self { id: spec.id, body })
    }

    /// The id a scene places it by.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The body with every name expanded, parsed and typed.
    #[must_use]
    pub fn body(&self) -> &ResolvedBody {
        &self.body
    }

    /// The materials in part-id order; `sky` among them is drawn as the backdrop.
    #[must_use]
    pub fn materials(&self) -> &[String] {
        &self.body.materials
    }

    /// The box around its bound points, low and high; none when it has no edge.
    #[must_use]
    pub fn bounds(&self) -> Option<[[f32; 3]; 2]> {
        bounding_box(&self.body.bound)
    }

    /// The prop at `p` (its own space) at a time of day (0 day, 1 dusk, 2 night).
    pub fn sample(&self, p: [f32; 3], time_of_day: f32) -> Result<BodySample, BodyError> {
        Ok(PosedBody::new(&self.body, &[Value::F(time_of_day)]).sample(p))
    }
}
