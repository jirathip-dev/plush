use std::collections::BTreeMap;
use std::sync::LazyLock;

use plushspec::{PlushRigPose, cycle, pose_library};

static LIBRARY: LazyLock<BTreeMap<String, PlushRigPose>> = LazyLock::new(|| {
    let json = include_str!("../../../spec/fixtures/neutral-poses.poses.json");
    pose_library(json).unwrap_or_default()
});

/// Facial expression presets mapped onto plush rig channels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Expression {
    #[default]
    Neutral,
    Focused,
    Happy,
    Alert,
    Tired,
    Strain,
    Sleepy,
}

impl Expression {
    pub(crate) fn still(self) -> PlushRigPose {
        let name = match self {
            Self::Neutral => "expression.neutral",
            Self::Focused => "expression.focused",
            Self::Happy => "expression.happy",
            Self::Alert => "expression.alert",
            Self::Tired => "expression.tired",
            Self::Strain => "expression.strain",
            Self::Sleepy => "expression.sleepy",
        };
        LIBRARY.get(name).cloned().unwrap_or_default()
    }

    /// The preset as blendable channels.
    #[must_use]
    pub fn face(self) -> Face {
        let (eye, brow, open) = self.face_shape();
        Face {
            eye,
            brow,
            mouth: if open { 1.0 } else { 0.0 },
        }
    }

    /// Vertical eye scale and brow tilt in radians for articulated face rendering.
    #[must_use]
    pub const fn face_shape(self) -> (f32, f32, bool) {
        match self {
            Self::Neutral => (1.0, 0.0, false),
            Self::Focused => (0.68, -0.22, false),
            Self::Happy => (0.52, 0.18, true),
            Self::Alert => (1.28, 0.24, true),
            Self::Tired => (0.58, 0.16, false),
            Self::Strain => (0.45, -0.34, true),
            Self::Sleepy => (0.22, 0.12, false),
        }
    }
}

/// Continuous face channels: eye height, brow tilt in radians, and mouth size with 0 shut.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    pub eye: f32,
    pub brow: f32,
    pub mouth: f32,
}

impl Default for Face {
    fn default() -> Self {
        Expression::Neutral.face()
    }
}

impl Face {
    /// The face `t` of the way to `to`. Time outside [0, 1] clamps and invalid time stays here.
    #[must_use]
    pub fn toward(self, to: Self, t: f32) -> Self {
        let t = if t.is_finite() {
            t.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let mix = |a: f32, b: f32| a + (b - a) * t;
        Self {
            eye: mix(self.eye, to.eye),
            brow: mix(self.brow, to.brow),
            mouth: mix(self.mouth, to.mouth),
        }
    }
}

/// High-level character activity used to author blended production animations.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Activity {
    #[default]
    Idle,
    Walk,
    Carry,
    Work,
    Celebrate,
    Rest,
    Sleep,
}

impl Activity {
    const fn name(self) -> &'static str {
        match self {
            Self::Idle => "activity.idle",
            Self::Walk => "activity.walk",
            Self::Carry => "activity.carry",
            Self::Work => "activity.work",
            Self::Celebrate => "activity.celebrate",
            Self::Rest => "activity.rest",
            Self::Sleep => "activity.sleep",
        }
    }
}

/// The neutral library's cycle of `activity` at `phase` radians; its own eyes or open mouth win over `expression`.
#[must_use]
pub fn activity_pose(activity: Activity, expression: Expression, phase: f32) -> PlushRigPose {
    let mut pose = cycle(&LIBRARY, activity.name(), phase).unwrap_or_default();
    let face = expression.still();
    if pose.eyes == "open" {
        pose.eyes = face.eyes;
    }
    pose.mouth.0 |= face.mouth.0;
    pose
}
