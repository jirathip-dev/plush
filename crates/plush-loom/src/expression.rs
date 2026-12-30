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
        let name = format!("expression.{self:?}").to_lowercase();
        LIBRARY.get(&name).cloned().unwrap_or_default()
    }

    /// The preset as a setting of the face's controls.
    #[must_use]
    pub fn face(self) -> Face {
        let [wide, squint, raise, knit, open, smile] = match self {
            Self::Neutral => [0.0; 6],
            Self::Focused => [-0.32, 0.0, 0.0, 0.366_667, 0.0, 0.0],
            Self::Happy => [0.0, 0.48, 0.3, 0.0, 1.0, 0.5],
            Self::Alert => [0.466_667, 0.0, 0.4, 0.0, 1.0, 0.5],
            Self::Tired => [-0.42, 0.0, 0.266_667, 0.0, 0.0, 0.0],
            Self::Strain => [-0.55, 0.0, 0.0, 0.566_667, 1.0, 0.0],
            Self::Sleepy => [-0.78, 0.0, 0.2, 0.0, 0.0, 0.0],
            Self::Sad => [-0.22, 0.0, 0.1, -0.6, 0.0, -0.9],
            Self::Angry => [-0.24, 0.2, 0.0, 0.55, 0.0, -0.75],
            Self::Surprised => [0.9, 0.0, 0.8, 0.0, 0.7, -0.45],
        };
        Face {
            wide: Sides::both(wide),
            squint: Sides::both(squint),
            raise: Sides::both(raise),
            knit: Sides::both(knit),
            open,
            smile: Sides::both(smile),
            ..Face::default()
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

/// The neutral library's cycle of `activity` at `phase` radians; its own eyes or open mouth win over `expression`.
#[must_use]
pub fn activity_pose(activity: Activity, expression: Expression, phase: f32) -> PlushRigPose {
    let name = format!("activity.{activity:?}").to_lowercase();
    let mut pose = cycle(&LIBRARY, &name, phase).unwrap_or_default();
    let face = expression.still();
    if pose.eyes == "open" {
        pose.eyes = face.eyes;
    }
    pose.mouth.0 |= face.mouth.0;
    pose
}

#[cfg(test)]
mod tests {
    #[cfg(not(target_family = "wasm"))]
    mod property_expression;
}
