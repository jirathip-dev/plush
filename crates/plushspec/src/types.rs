use crate::body::BodyError;
use crate::body::model::PlushBody;
use crate::body::resolve::ResolvedBody;
use crate::convert;
use crate::looks;
use crate::rig::PlushRigSpec;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PlushMood {
    Cozy,
    Happy,
    Curious,
    Sleepy,
    Surprised,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlushPalette {
    pub fur: [f32; 3],
    pub belly: [f32; 3],
    pub inner_ear: [f32; 3],
    pub muzzle: [f32; 3],
    pub paw_pad: [f32; 3],
    pub blush: [f32; 3],
    pub stitch: [f32; 3],
    pub shoe_upper: [f32; 3],
    pub shoe_sole: [f32; 3],
    pub shoe_accent: [f32; 3],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlushProportions {
    pub body_scale: [f32; 3],
    pub head_scale: [f32; 3],
    pub fur_amplitude: f32,
    pub wrap_diffuse: f32,
    pub rim_strength: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlushVoiceProfile {
    pub animalese_pitch_hz: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tts_voice: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PlushGait {
    pub stride_length: f32,
    pub step_height: f32,
    pub hop_bias: f32,
    pub body_bob: f32,
    pub arm_swing: f32,
    pub ear_bounce: f32,
    pub tail_sway: f32,
    pub pace: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PrimitiveKind {
    Sphere,
    Ellipsoid,
    RoundBox,
    Capsule,
    RoundCone,
    Cylinder,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlushPrimitive {
    pub id: String,
    pub kind: PrimitiveKind,
    pub center: Option<[f32; 3]>,
    pub radii: Option<[f32; 3]>,
    pub half_extents: Option<[f32; 3]>,
    pub a: Option<[f32; 3]>,
    pub b: Option<[f32; 3]>,
    pub r: Option<f32>,
    pub r1: Option<f32>,
    pub r2: Option<f32>,
    pub h: Option<f32>,
    pub smin_k: f32,
    pub material: String,
}

impl PlushPrimitive {
    /// Validates that all fields required by `self.kind` are present.
    pub fn validate(&self) -> Result<(), PlushSpecError> {
        let req = |present: bool, field: &'static str| -> Result<(), PlushSpecError> {
            if present {
                Ok(())
            } else {
                Err(PlushSpecError::MissingPrimitiveField {
                    id: self.id.clone(),
                    field,
                })
            }
        };
        match self.kind {
            PrimitiveKind::Sphere => {
                req(self.center.is_some(), "center")?;
                req(self.r.is_some(), "r")
            }
            PrimitiveKind::Ellipsoid => {
                req(self.center.is_some(), "center")?;
                req(self.radii.is_some(), "radii")
            }
            PrimitiveKind::RoundBox => {
                req(self.center.is_some(), "center")?;
                req(self.half_extents.is_some(), "half_extents")?;
                req(self.r.is_some(), "r")
            }
            PrimitiveKind::Capsule => {
                req(self.a.is_some(), "a")?;
                req(self.b.is_some(), "b")?;
                req(self.r.is_some(), "r")
            }
            PrimitiveKind::RoundCone => {
                req(self.a.is_some(), "a")?;
                req(self.b.is_some(), "b")?;
                req(self.r1.is_some(), "r1")?;
                req(self.r2.is_some(), "r2")
            }
            PrimitiveKind::Cylinder => {
                req(self.center.is_some(), "center")?;
                req(self.r.is_some(), "r")?;
                req(self.h.is_some(), "h")
            }
        }
    }
}

/// A plush character's recipe, schema v3: colours, lighting, voice, gait, rig and body (BODY.md).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlushSpec {
    pub schema_version: u32,
    pub id: String,
    pub display_name: String,
    pub species: String,
    pub tagline: String,
    pub palette: PlushPalette,
    pub proportions: PlushProportions,
    pub voice: PlushVoiceProfile,
    pub gait: PlushGait,
    pub rig: PlushRigSpec,
    pub body: PlushBody,
    #[serde(skip)]
    pub chalk: f32,
}

impl PlushSpec {
    /// Decodes a recipe, reading `schema_version` first and converting an older one, then resolving its body.
    pub fn from_json_str(input: &str) -> Result<Self, PlushSpecError> {
        let (tree, _) = convert::plush_tree(input)?;
        Self::from_current(tree)
    }

    pub(crate) fn from_current(tree: serde_json::Value) -> Result<Self, PlushSpecError> {
        looks::plush(&tree)?;
        let spec: Self = serde_json::from_value(tree)?;
        spec.resolved_body()?;
        Ok(spec)
    }

    /// The body with every name expanded, parsed and typed.
    pub fn resolved_body(&self) -> Result<ResolvedBody, BodyError> {
        ResolvedBody::new(&self.body)
    }

    /// The same plush wearing `outfit`: its body fragment layered on, its shoe colours and chalk.
    pub fn wearing(&self, outfit: &PlushOutfit) -> Result<Self, PlushSpecError> {
        if let Some(taken) = outfit
            .body
            .materials
            .iter()
            .find(|m| self.body.materials.contains(m))
        {
            return Err(PlushSpecError::OutfitMaterialTaken {
                material: taken.clone(),
            });
        }
        let mut dressed = self.clone();
        dressed.body = self.body.merged(&outfit.body);
        if let Some(chalk) = outfit.chalk {
            dressed.chalk = chalk;
        }
        if let Some(c) = outfit.palette.shoe_upper {
            dressed.palette.shoe_upper = c;
        }
        if let Some(c) = outfit.palette.shoe_sole {
            dressed.palette.shoe_sole = c;
        }
        if let Some(c) = outfit.palette.shoe_accent {
            dressed.palette.shoe_accent = c;
        }
        Ok(dressed)
    }
}

pub use crate::error::{PlushSpecError, SCENE_SCHEMA_VERSION, SUPPORTED_SCHEMA_VERSION};
pub use crate::outfit::{OutfitPalette, PlushOutfit};
pub use crate::scene::{
    SceneBackdrop, SceneCameraSpec, SceneLightingSpec, SceneSpec, SceneWaypoint,
};
