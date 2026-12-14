use crate::records::Vec3;
use std::collections::HashMap;

/// The recipe's colours (BODY.md §4), linear in 0 to 1 as written.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Palette {
    pub fur: Vec3,
    pub belly: Vec3,
    pub inner_ear: Vec3,
    pub muzzle: Vec3,
    pub paw_pad: Vec3,
    pub blush: Vec3,
    pub stitch: Vec3,
    pub shoe_upper: Vec3,
    pub shoe_sole: Vec3,
    pub shoe_accent: Vec3,
}

/// The recipe's body and head scales, fur pile and shading strengths.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Proportions {
    pub body_scale: Vec3,
    pub head_scale: Vec3,
    pub fur_amplitude: f32,
    pub wrap_diffuse: f32,
    pub rim_strength: f32,
}

/// The recipe's voice: its Animalese pitch and the speech voice it hints at.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct VoiceProfile {
    pub animalese_pitch_hz: f64,
    pub tts_voice: Option<String>,
}

/// The recipe's walk (MATH.md §5).
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct Gait {
    pub stride_length: f32,
    pub step_height: f32,
    pub hop_bias: f32,
    pub body_bob: f32,
    pub arm_swing: f32,
    pub ear_bounce: f32,
    pub tail_sway: f32,
    pub pace: f32,
}

/// The gait at one phase and speed (MATH.md §5).
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct GaitPose {
    pub foot_l_z: f32,
    pub foot_r_z: f32,
    pub foot_l_y: f32,
    pub foot_r_y: f32,
    pub pelvis_y_offset: f32,
    pub torso_roll: f32,
    pub arm_l_swing: f32,
    pub arm_r_swing: f32,
    pub ear_bounce: f32,
    pub tail_yaw: f32,
}

/// A named set of points on a bone, with its optional directions and radii.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Mark {
    pub bone: String,
    pub points: Vec<Vec3>,
    pub scale: f32,
    pub directions: Option<Vec<Vec3>>,
    pub radii: Option<Vec3>,
}

/// The rig's marks and the tail's root on the hips.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct RigInfo {
    pub tail_root: Vec3,
    pub marks: HashMap<String, Mark>,
}

/// What a host reads of a recipe: its names, palette, proportions, gait, voice, materials and rig marks.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct PlushInfo {
    pub id: String,
    pub display_name: String,
    pub species: String,
    pub tagline: String,
    pub palette: Palette,
    pub proportions: Proportions,
    pub gait: Gait,
    pub voice: VoiceProfile,
    pub materials: Vec<String>,
    pub rig: RigInfo,
    pub chalk: f32,
}

impl PlushInfo {
    pub(crate) fn of(plush: &plushspec::Plush) -> Self {
        let spec = plush.spec();
        let p = &spec.palette;
        let shape = &spec.proportions;
        let g = spec.gait;
        Self {
            id: spec.id.clone(),
            display_name: spec.display_name.clone(),
            species: spec.species.clone(),
            tagline: spec.tagline.clone(),
            palette: Palette {
                fur: p.fur.into(),
                belly: p.belly.into(),
                inner_ear: p.inner_ear.into(),
                muzzle: p.muzzle.into(),
                paw_pad: p.paw_pad.into(),
                blush: p.blush.into(),
                stitch: p.stitch.into(),
                shoe_upper: p.shoe_upper.into(),
                shoe_sole: p.shoe_sole.into(),
                shoe_accent: p.shoe_accent.into(),
            },
            proportions: Proportions {
                body_scale: shape.body_scale.into(),
                head_scale: shape.head_scale.into(),
                fur_amplitude: shape.fur_amplitude,
                wrap_diffuse: shape.wrap_diffuse,
                rim_strength: shape.rim_strength,
            },
            gait: g.into(),
            voice: VoiceProfile {
                animalese_pitch_hz: spec.voice.animalese_pitch_hz,
                tts_voice: spec.voice.tts_voice.clone(),
            },
            materials: plush.materials().to_vec(),
            rig: RigInfo {
                tail_root: spec.rig.tail_root.into(),
                marks: spec
                    .rig
                    .marks
                    .iter()
                    .map(|(name, m)| {
                        let mark = Mark {
                            bone: m.bone.clone(),
                            points: m.points.iter().copied().map(Vec3::from).collect(),
                            scale: m.scale,
                            directions: m
                                .directions
                                .as_ref()
                                .map(|d| d.iter().copied().map(Vec3::from).collect()),
                            radii: m.radii.map(Vec3::from),
                        };
                        (name.clone(), mark)
                    })
                    .collect(),
            },
            chalk: spec.chalk,
        }
    }
}

mirror!(
    plushspec::PlushGait,
    Gait,
    [
        stride_length,
        step_height,
        hop_bias,
        body_bob,
        arm_swing,
        ear_bounce,
        tail_sway,
        pace
    ]
);
