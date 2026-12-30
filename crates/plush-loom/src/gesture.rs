use plushspec::{PlushRigPose, blend};

use crate::{Cue, Mark};

/// One-shot upper-body motion over a host-supplied pose. The feet and face stay under host control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    Strike,
    Brace,
    Aim,
    Cast,
    Recoil,
}

impl Gesture {
    /// Normalized time when the motion reaches its key pose.
    #[must_use]
    pub const fn peak(self) -> f32 {
        match self {
            Self::Recoil => 0.18,
            Self::Brace => 0.36,
            Self::Strike => 0.48,
            Self::Cast => 0.56,
            Self::Aim => 0.64,
        }
    }

    /// The moment to place sound or an effect: a blow landing or being met, or a shot or spell let go.
    #[must_use]
    pub const fn marks(self) -> [Mark; 1] {
        let cue = match self {
            Self::Strike | Self::Brace | Self::Recoil => Cue::Impact,
            Self::Aim | Self::Cast => Cue::Release,
        };
        [Mark::new(cue, self.peak())]
    }

    /// Samples the motion on `base`, returning it unchanged outside (0, 1) or for invalid time.
    #[must_use]
    pub fn sample(self, base: &PlushRigPose, progress: f32) -> PlushRigPose {
        if !(progress > 0.0 && progress < 1.0) {
            return base.clone();
        }
        let peak = self.peak();
        let mut target = base.clone();
        self.accent(&mut target);
        let lift = peak * 0.6;
        if progress >= peak {
            return swing(&target, base, ease((progress - peak) / (1.0 - peak)));
        }
        if !matches!(self, Self::Strike | Self::Cast) {
            return swing(base, &target, ease(progress / peak));
        }
        let mut raised = base.clone();
        raised.arm_r = [-145.0, 42.0];
        raised.elbow_r = 10.0;
        raised.lean = -10.0;
        raised.roll = -8.0;
        if progress < lift {
            swing(base, &raised, ease(progress / lift))
        } else {
            swing(&raised, &target, ease((progress - lift) / (peak - lift)))
        }
    }

    fn accent(self, pose: &mut PlushRigPose) {
        let (left, right, elbows, lean, roll) = match self {
            Self::Strike => ([-30.0, -20.0], [-91.0, -4.0], (12.0, 9.0), 18.0, 7.0),
            Self::Brace => ([-55.0, 6.0], [-55.0, -6.0], (56.0, 56.0), 10.0, 0.0),
            Self::Aim => ([-83.0, 8.0], [-52.0, -2.0], (8.0, 62.0), 3.0, 3.0),
            Self::Cast => ([-90.0, 6.0], [-90.0, -6.0], (7.0, 7.0), 8.0, 0.0),
            Self::Recoil => ([-35.0, -21.0], [-35.0, 21.0], (15.0, 15.0), -24.0, -8.0),
        };
        (pose.arm_l, pose.arm_r) = (left, right);
        (pose.elbow_l, pose.elbow_r) = elbows;
        (pose.lean, pose.roll) = (lean, roll);
    }
}

pub(crate) fn swing(from: &PlushRigPose, to: &PlushRigPose, weight: f32) -> PlushRigPose {
    let mut pose = blend(from, to, weight);
    let arc = 4.0 * weight * (1.0 - weight) * ARC;
    let climb = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).abs() / 90.0;
    pose.arm_l[1] -= arc * climb(from.arm_l, to.arm_l);
    pose.arm_r[1] += arc * climb(from.arm_r, to.arm_r);
    pose
}

const ARC: f32 = 30.0;

pub(crate) fn ease(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
pub(crate) mod tests {
    #[cfg(not(target_family = "wasm"))]
    pub(crate) mod any;
    #[cfg(not(target_family = "wasm"))]
    mod property_gesture;
}
