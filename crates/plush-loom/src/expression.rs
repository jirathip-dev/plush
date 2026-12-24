use plushspec::PlushRigPose;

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
    /// Canonical eye channel label recognised by plush recipes and articulated rigs.
    #[must_use]
    pub const fn eye_label(self) -> &'static str {
        match self {
            Self::Neutral => "open",
            Self::Focused => "narrow",
            Self::Happy => "happy",
            Self::Alert => "wide",
            Self::Tired | Self::Sleepy => "sleepy",
            Self::Strain => "strain",
        }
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

/// Builds a rig pose for `activity` and `expression` at continuous cycle `phase` in radians.
#[must_use]
pub fn activity_pose(activity: Activity, expression: Expression, phase: f32) -> PlushRigPose {
    let phase = if phase.is_finite() { phase } else { 0.0 };
    let mut pose = PlushRigPose {
        view: 0.0,
        eyes: expression.eye_label().to_owned(),
        ..PlushRigPose::default()
    };
    pose.mouth.0 = matches!(expression, Expression::Happy | Expression::Alert);
    apply_activity(&mut pose, activity, phase.sin(), phase.cos());
    pose
}

fn apply_activity(pose: &mut PlushRigPose, activity: Activity, swing: f32, bob: f32) {
    match activity {
        Activity::Idle => {
            pose.head = [2.0 * swing, 5.0 * bob, 2.0 * swing];
            pose.tail = 8.0 * swing;
        }
        Activity::Walk => {
            pose.lean = 6.0;
            pose.head = [-3.0, 0.0, 2.5 * swing];
        }
        Activity::Carry => {
            pose.lean = 10.0;
            pose.arm_l = [-96.0, 14.0];
            pose.arm_r = [-96.0, -14.0];
            (pose.elbow_l, pose.elbow_r) = (42.0, 42.0);
            pose.head = [-6.0, 0.0, 2.0 * swing];
        }
        Activity::Work => {
            pose.lean = 14.0 + 5.0 * swing;
            pose.arm_l = [-78.0 + 18.0 * swing, 10.0];
            pose.arm_r = [-108.0 - 28.0 * swing, -8.0];
            (pose.elbow_l, pose.elbow_r) = (34.0, 48.0 + 14.0 * bob);
            pose.head = [10.0 + 4.0 * swing, 4.0 * bob, 0.0];
            pose.tail = 14.0 * bob;
        }
        Activity::Celebrate => {
            pose.y = 0.08 * swing.abs();
            pose.arm_l = [-155.0 + 12.0 * swing, -22.0];
            pose.arm_r = [-155.0 - 12.0 * swing, 22.0];
            pose.head = [-12.0, 6.0 * swing, 4.0 * bob];
            pose.tail = 24.0 * swing;
            pose.mouth.0 = true;
        }
        Activity::Rest => {
            (pose.y, pose.lean) = (-0.06, 8.0);
            pose.head = [8.0, 10.0 * swing, 4.0 * bob];
            (pose.arm_l, pose.arm_r) = ([-36.0, -10.0], [-36.0, 10.0]);
        }
        Activity::Sleep => {
            (pose.y, pose.lean) = (-0.18, 22.0);
            pose.head = [26.0, 0.0, 8.0 * swing];
            (pose.arm_l, pose.arm_r) = ([-24.0, 16.0], [-24.0, -16.0]);
            "shut".clone_into(&mut pose.eyes);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn activity_poses_distinguish_expressions_and_motions() {
        let carry = activity_pose(Activity::Carry, Expression::Focused, 0.5);
        let sleep = activity_pose(Activity::Sleep, Expression::Sleepy, 0.5);
        let cheer = activity_pose(Activity::Celebrate, Expression::Happy, 1.0);
        assert_eq!(carry.eyes, "narrow");
        assert_eq!(sleep.eyes, "shut");
        assert!(cheer.mouth.0);
        assert!(carry.arm_l[0] < sleep.arm_l[0]);
        assert!(cheer.arm_l[0] < carry.arm_l[0]);
    }
}
