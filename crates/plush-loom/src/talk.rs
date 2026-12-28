use std::f32::consts::TAU;

use plushspec::PlushRigPose;

use crate::gesture::{ease, swing};
use crate::{Expression, Face, Sides};

const RISE: f32 = 0.22;

/// Conversation gestures that move the head, arms and lean of a host's standing pose, never its feet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Talk {
    Greet,
    Explain,
    Refuse,
    Agree,
    Plead,
    Laugh,
    Think,
}

impl Talk {
    pub const ALL: [Self; 7] = [
        Self::Greet,
        Self::Explain,
        Self::Refuse,
        Self::Agree,
        Self::Plead,
        Self::Laugh,
        Self::Think,
    ];

    /// Samples the gesture on `base`, returning it unchanged outside (0, 1) or for invalid time.
    #[must_use]
    pub fn sample(self, base: &PlushRigPose, progress: f32) -> PlushRigPose {
        if !(progress > 0.0 && progress < 1.0) {
            return base.clone();
        }
        let weight = envelope(progress);
        let mut held = base.clone();
        self.hold(&mut held);
        let mut pose = swing(base, &held, weight);
        self.beat(&mut pose, progress, weight);
        pose
    }

    /// Blends `face` smoothly into the gesture's expression and back again. Its gaze and blinks stay the host's.
    #[must_use]
    pub fn face(self, face: Face, progress: f32) -> Face {
        if !(progress > 0.0 && progress < 1.0) {
            return face;
        }
        let syllable = |count: f32| 0.5 - 0.5 * (progress * count * TAU).cos();
        let told = match self {
            Self::Greet | Self::Agree => Expression::Happy.face(),
            Self::Explain => Face {
                open: syllable(6.0),
                ..Face::default()
            },
            Self::Refuse => Expression::Focused.face(),
            Self::Plead => Face {
                wide: Sides::both(0.3),
                knit: Sides::both(-0.566_667),
                open: 0.5 * syllable(3.0),
                smile: Sides::both(-0.5),
                ..Face::default()
            },
            Self::Laugh => Face {
                squint: Sides::both(0.66),
                open: 0.8 + 0.5 * syllable(5.0),
                ..Expression::Happy.face()
            },
            Self::Think => Face {
                wide: Sides::both(-0.2),
                knit: Sides::both(0.184_095),
                ..Face::default()
            },
        };
        let told = Face {
            gaze: face.gaze,
            blink: face.blink,
            ..told
        };
        face.toward(told, envelope(progress))
    }

    fn hold(self, pose: &mut PlushRigPose) {
        match self {
            Self::Greet => {
                pose.head = [-4.0, 0.0, 7.0];
                (pose.arm_r, pose.elbow_r) = ([-150.0, 48.0], 14.0);
                pose.arm_l[1] -= 12.0;
            }
            Self::Explain => {
                (pose.arm_l, pose.arm_r) = ([-60.0, -26.0], [-60.0, 26.0]);
                (pose.elbow_l, pose.elbow_r) = (38.0, 38.0);
                pose.lean += 4.0;
            }
            Self::Refuse => {
                (pose.arm_l, pose.arm_r) = ([-62.0, -14.0], [-62.0, 14.0]);
                (pose.elbow_l, pose.elbow_r) = (30.0, 30.0);
                pose.head = [6.0, 0.0, 0.0];
                pose.lean -= 6.0;
            }
            Self::Agree => {
                pose.head = [6.0, 0.0, 0.0];
                pose.arm_l[1] -= 12.0;
                pose.arm_r[1] += 12.0;
                pose.lean += 5.0;
            }
            Self::Plead => {
                (pose.arm_l, pose.arm_r) = ([-66.0, 6.0], [-66.0, -6.0]);
                (pose.elbow_l, pose.elbow_r) = (40.0, 40.0);
                pose.head = [-12.0, 0.0, 8.0];
                pose.lean += 12.0;
            }
            Self::Laugh => {
                (pose.arm_l, pose.arm_r) = ([-48.0, -20.0], [-48.0, 20.0]);
                (pose.elbow_l, pose.elbow_r) = (52.0, 52.0);
                pose.head = [-14.0, 0.0, 0.0];
                pose.lean -= 8.0;
            }
            Self::Think => {
                (pose.arm_r, pose.elbow_r) = ([-66.0, -4.0], 58.0);
                (pose.arm_l, pose.elbow_l) = ([-46.0, -18.0], 40.0);
                pose.head = [-5.0, 14.0, 9.0];
                pose.lean -= 2.0;
            }
        }
    }

    fn beat(self, pose: &mut PlushRigPose, progress: f32, weight: f32) {
        let wave = |count: f32| (progress * count * TAU).sin() * weight;
        match self {
            Self::Greet => pose.arm_r[1] += 13.0 * wave(4.0),
            Self::Explain => {
                pose.arm_l[0] += 11.0 * wave(3.0);
                pose.arm_r[0] -= 11.0 * wave(3.0);
                pose.head[0] += 4.0 * wave(3.0);
                pose.head[1] += 6.0 * wave(1.0);
            }
            Self::Refuse => {
                pose.head[1] += 24.0 * wave(3.0);
                pose.arm_l[1] -= 7.0 * wave(3.0).abs();
                pose.arm_r[1] += 7.0 * wave(3.0).abs();
            }
            Self::Agree => pose.head[0] += 13.0 * wave(3.0),
            Self::Plead => {
                pose.arm_l[0] += 4.0 * wave(5.0);
                pose.arm_r[0] += 4.0 * wave(5.0);
                pose.head[2] -= 4.0 * wave(2.0);
            }
            Self::Laugh => {
                pose.lean += 3.0 * wave(5.0);
                pose.head[0] += 6.0 * wave(5.0);
                pose.arm_l[1] -= 4.0 * wave(5.0).abs();
                pose.arm_r[1] += 4.0 * wave(5.0).abs();
            }
            Self::Think => {
                pose.head[2] += 4.0 * wave(2.0);
                pose.arm_r[0] += 2.0 * wave(3.0);
            }
        }
    }
}

fn envelope(progress: f32) -> f32 {
    ease((progress / RISE).min(1.0)) * ease(((1.0 - progress) / RISE).min(1.0))
}
