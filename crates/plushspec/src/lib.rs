pub mod body;
pub mod convert;
mod error;
pub mod gait;
mod looks;
mod motion;
mod outfit;
mod plush;
#[cfg(kani)]
mod proofs;
mod prop;
pub mod rig;
mod scene;
pub mod sdf;
pub mod types;
pub mod walk;

pub use body::BodyError;
pub use body::expr::Expr;
pub use body::model::{PlushBody, PlushLet, PlushPaint, PlushPaintRule, PlushPart, PlushSpace};
pub use body::posed::PosedBody;
pub use body::resolve::ResolvedBody;
pub use body::sample::{BodyChannels, BodySample, Surface};
pub use body::typing::BodyType;
pub use error::MOTION_SCHEMA_VERSION;
pub use gait::{GaitPose, cycle_fraction, gait_fraction, sample_gait, walking_pose};
pub use motion::{SoftField, SoftFrame, SoftLate, SoftMark, SoftMotion, SoftPlace};
pub use plush::Plush;
pub use prop::Prop;
pub use rig::{
    Frame, Idle, Placement, PlushRigPose, PlushRigSkeleton, PlushRigSpec, blend, cycle, overlay,
    pose_library,
};
pub use sdf::{
    LightingInput, LightingResult, Vec3, aces_film, evaluate_plush_lighting, evaluate_primitive,
    sd_capsule, sd_cylinder, sd_ellipsoid, sd_round_box, sd_round_cone, sd_sphere, smin,
};
pub use types::{
    OutfitPalette, PlushGait, PlushMood, PlushOutfit, PlushPalette, PlushPrimitive,
    PlushProportions, PlushSpec, PlushSpecError, PlushVoiceProfile, PrimitiveKind,
    SCENE_SCHEMA_VERSION, SUPPORTED_SCHEMA_VERSION, SceneBackdrop, SceneCameraSpec,
    SceneLightingSpec, ScenePlacement, SceneSky, SceneSpec, SceneWaypoint,
};
