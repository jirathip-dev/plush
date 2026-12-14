#[macro_use]
mod mirror;

mod error;
mod info;
mod plush;
mod pose;
mod records;
mod scene;
mod voice;
mod walk;

pub use error::PlushError;
pub use info::{Gait, GaitPose, Mark, Palette, PlushInfo, Proportions, RigInfo, VoiceProfile};
pub use plush::{
    Plush, Shader, blend, convert_outfit, convert_plush, default_channels, gait_pose, pose_library,
    stand_pose,
};
pub use pose::Pose;
pub use records::{
    Bounds, Channels, Frame, Placement, Rotation, Sample, Skeleton, Surface, Vec2, Vec3, Vec4,
};
pub use scene::{
    Camera, Lighting, Placed, Prop, Scene, Sky, SkyColours, Waypoint, convert_scene, placed,
    props_shader, scene,
};
pub use voice::{Mood, Note, Synth, Tone, Viseme, Voice, animalese_note, viseme_of};
pub use walk::{Feet, Ground, GroundPoint, Stance, Walker, level};

uniffi::setup_scaffolding!();
