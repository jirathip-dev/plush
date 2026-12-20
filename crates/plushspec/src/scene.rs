use crate::convert;
use crate::error::PlushSpecError;
use serde::{Deserialize, Serialize};

/// The sky's horizon and zenith colours at day, dusk and night.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneSky {
    pub day: [[f32; 3]; 2],
    pub dusk: [[f32; 3]; 2],
    pub night: [[f32; 3]; 2],
}

/// What is drawn where no prop is: the sky.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneBackdrop {
    pub sky: SceneSky,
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
    pub accent_power: [f32; 3],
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

/// One prop placed by id: where, turned how far, how large, and whether the figure's shadow falls on it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScenePlacement {
    pub prop: String,
    pub at: [f32; 3],
    pub yaw: f32,
    pub scale: f32,
    pub shadowed: bool,
}

/// A scene, schema v2: the sky, the camera, the lights, the walk spots and the placed props.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneSpec {
    pub schema_version: u32,
    pub id: String,
    pub display_name: String,
    pub backdrop: SceneBackdrop,
    pub camera: SceneCameraSpec,
    pub lighting: SceneLightingSpec,
    pub waypoints: Vec<SceneWaypoint>,
    pub props: Vec<ScenePlacement>,
}

impl SceneSpec {
    /// Decodes a scene, reading `schema_version` first and converting an older one.
    pub fn from_json_str(input: &str) -> Result<Self, PlushSpecError> {
        let (tree, _) = convert::scene_tree(input)?;
        Ok(serde_json::from_value(tree)?)
    }
}
