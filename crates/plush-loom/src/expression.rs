use std::collections::BTreeMap;
use std::sync::LazyLock;

use plushspec::{PlushRigPose, cycle, pose_library};

use crate::{Face, Sides};

static LIBRARY: LazyLock<BTreeMap<String, PlushRigPose>> = LazyLock::new(|| {
    let json = include_str!("../../../spec/fixtures/neutral-poses.poses.json");
    pose_library(json).unwrap_or_default()
});

/// Set faces: each a portrait pose and a setting of the [`Face`] controls.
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
    Sad,
    Angry,
    Surprised,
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
            Self::Sad => "expression.sad",
            Self::Angry => "expression.angry",
            Self::Surprised => "expression.surprised",
        };
        LIBRARY.get(name).cloned().unwrap_or_default()
    }

    /// The preset as a setting of the face's controls.
    #[must_use]
    pub fn face(self) -> Face {
        let both = Sides::both;
        let rest = Face::default();
        match self {
            Self::Neutral => rest,
            Self::Focused => Face {
                wide: both(-0.32),
                knit: both(0.366_667),
                ..rest
            },
            Self::Happy => Face {
                squint: both(0.48),
                raise: both(0.3),
                open: 1.0,
                smile: both(0.5),
                ..rest
            },
            Self::Alert => Face {
                wide: both(0.466_667),
                raise: both(0.4),
                open: 1.0,
                smile: both(0.5),
                ..rest
            },
            Self::Tired => Face {
                wide: both(-0.42),
                raise: both(0.266_667),
                ..rest
            },
            Self::Strain => Face {
                wide: both(-0.55),
                knit: both(0.566_667),
                open: 1.0,
                ..rest
            },
            Self::Sleepy => Face {
                wide: both(-0.78),
                raise: both(0.2),
                ..rest
            },
            Self::Sad | Self::Angry | Self::Surprised => self.mood(),
        }
    }

    fn mood(self) -> Face {
        let both = Sides::both;
        let rest = Face::default();
        match self {
            Self::Sad => Face {
                wide: both(-0.22),
                raise: both(0.1),
                knit: both(-0.6),
                smile: both(-0.9),
                ..rest
            },
            Self::Angry => Face {
                wide: both(-0.24),
                squint: both(0.2),
                knit: both(0.55),
                smile: both(-0.75),
                ..rest
            },
            Self::Surprised => Face {
                wide: both(0.9),
                raise: both(0.8),
                open: 0.7,
                smile: both(-0.45),
                ..rest
            },
            _ => rest,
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
