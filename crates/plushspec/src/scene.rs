use crate::error::{PlushSpecError, SCENE_SCHEMA_VERSION, check_schema_version};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SceneBackdrop {
    Room,
    Outdoor,
    Studio,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneCameraSpec {
    pub target: [f32; 3],
    pub distance: f32,
    pub height: f32,
    pub focal_length: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneLightingSpec {
    pub key_dir: [f32; 3],
    pub accent_pos: [f32; 3],
    pub accent_color: [f32; 3],
    pub day_key: [f32; 3],
    pub dusk_key: [f32; 3],
    pub night_key: [f32; 3],
    pub day_ambient: [f32; 3],
    pub dusk_ambient: [f32; 3],
    pub night_ambient: [f32; 3],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneWaypoint {
    pub pos_xz: [f32; 2],
    pub yaw: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneSpec {
    pub schema_version: u32,
    pub id: String,
    pub display_name: String,
    pub backdrop: SceneBackdrop,
    pub camera: SceneCameraSpec,
    pub lighting: SceneLightingSpec,
    pub waypoints: Vec<SceneWaypoint>,
}

impl SceneSpec {
    /// Decodes a `SceneSpec` JSON payload, checking `schema_version` before full decoding.
    pub fn from_json_str(input: &str) -> Result<Self, PlushSpecError> {
        check_schema_version(input, SCENE_SCHEMA_VERSION)?;
        Ok(serde_json::from_str(input)?)
    }
}
