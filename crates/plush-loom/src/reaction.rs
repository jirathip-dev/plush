use plushspec::PlushRigPose;

use crate::face;
use crate::gesture::ease;
use crate::ground::{Ankle, Posture, sole};
use crate::reaction_keys::{DEFEAT, DODGE, DOWN, GET_UP, KNOCKDOWN, Key, Place, STAGGER};
use crate::talk::part;
use crate::{BodyShape, Cue, Foot, Mark};

/// Whole-body motion over a host's pose that keeps the feet and hips on the ground and leaves the face alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reaction {
    Dodge,
    Stagger,
    Knockdown,
    Downed,
    GetUp,
    Defeat,
}

const DODGE_MARKS: [Mark; 0] = [];
const STAGGER_MARKS: [Mark; 3] = [
    Mark::new(Cue::Impact, 0.20),
    Mark::new(Cue::Footfall(Foot::Right), 0.42),
    Mark::new(Cue::Footfall(Foot::Right), 1.0),
];
const KNOCKDOWN_MARKS: [Mark; 2] = [Mark::new(Cue::Impact, 0.20), Mark::new(Cue::Impact, 0.56)];
const GET_UP_MARKS: [Mark; 2] = [
    Mark::new(Cue::Footfall(Foot::Left), 0.70),
    Mark::new(Cue::Footfall(Foot::Right), 0.70),
];
const DEFEAT_MARKS: [Mark; 1] = [Mark::new(Cue::Impact, 0.60)];

const TUCK: f32 = 90.0;

impl Reaction {
    pub const ALL: [Self; 6] = [
        Self::Dodge,
        Self::Stagger,
        Self::Knockdown,
        Self::Downed,
        Self::GetUp,
        Self::Defeat,
    ];

    /// Moments for sound and effects, in order of time.
    #[must_use]
    pub const fn marks(self) -> &'static [Mark] {
        match self {
            Self::Dodge | Self::Downed => &DODGE_MARKS,
            Self::Stagger => &STAGGER_MARKS,
            Self::Knockdown => &KNOCKDOWN_MARKS,
            Self::GetUp => &GET_UP_MARKS,
            Self::Defeat => &DEFEAT_MARKS,
        }
    }

    /// Whether the motion ends in a pose to hold and not in the caller's pose.
    #[must_use]
    pub const fn holds(self) -> bool {
        matches!(self, Self::Knockdown | Self::Downed | Self::Defeat)
    }

    /// Samples the motion on `base`, clamping progress to [0, 1]; a base that already lies returns unchanged.
    #[must_use]
    pub fn sample(self, shape: &BodyShape, base: &PlushRigPose, progress: f32) -> PlushRigPose {
        let t = face::part(progress);
        let leaves_base = !matches!(self, Self::Downed | Self::GetUp);
        let returns = matches!(self, Self::Dodge | Self::Stagger | Self::GetUp);
        if base.lie.0 || (leaves_base && t <= 0.0) || (returns && t >= 1.0) {
            return base.clone();
        }
        let stand = Posture::standing(shape, base);
        let start = if leaves_base {
            stand.clone()
        } else {
            DOWN.posture(shape, &stand)
        };
        let mut from = (0.0, start);
        for key in self.keys() {
            let to = key.posture(shape, &stand);
            if t < key.at {
                let through = (t - from.0) / (key.at - from.0);
                let weight = if key.falls {
                    through * through
                } else {
                    ease(through)
                };
                return from.1.toward(&to, weight).grounded(shape);
            }
            from = (key.at, to);
        }
        let mut last = from.1;
        if returns {
            let through = (t - from.0) / (1.0 - from.0);
            last = last.toward(&stand, ease(through));
        } else if matches!(self, Self::Downed) {
            let breath = 0.5 - 0.5 * (t * std::f32::consts::TAU).cos();
            last.pose.head[0] -= 3.0 * breath;
            part(&mut last.pose, 2.0 * breath);
        }
        last.grounded(shape)
    }

    const fn keys(self) -> &'static [Key] {
        match self {
            Self::Dodge => &DODGE,
            Self::Stagger => &STAGGER,
            Self::Knockdown => &KNOCKDOWN,
            Self::Downed => &[],
            Self::GetUp => &GET_UP,
            Self::Defeat => &DEFEAT,
        }
    }
}

impl Key {
    fn posture(&self, shape: &BodyShape, stand: &Posture) -> Posture {
        let mut to = stand.clone();
        let pose = &mut to.pose;
        [pose.lean, pose.roll] = self.body;
        pose.head = self.head;
        let [[left, left_out], [right, right_out]] = self.arms;
        (pose.arm_l, pose.arm_r) = ([left, -left_out], [right, right_out]);
        [pose.elbow_l, pose.elbow_r] = self.elbows;
        pose.tail += (TUCK - pose.tail) * self.tuck;
        to.sink = self.sink;
        let ([l, r], [left, right]) = (stand.ankles, self.feet);
        to.ankles = [place(shape, l, left, -1.0), place(shape, r, right, 1.0)];
        to
    }
}

fn place(shape: &BodyShape, stand: Ankle, place: Place, side: f32) -> Ankle {
    let rig = &shape.rig;
    let length = shape.leg_length();
    let mut ankle = stand;
    match place {
        Place::Back(by) => ankle.at.z -= by * length,
        Place::Ahead(out, ahead, toes) => {
            ankle.pitch = -toes;
            ankle.at.x = side * (rig.hip_joint[0] + out * length);
            ankle.at.y = sole(shape.foot, ankle.pitch);
            ankle.at.z = rig.hip_joint[2] + ahead * length;
        }
    }
    ankle
}

#[cfg(test)]
mod tests {
    #[cfg(not(target_family = "wasm"))]
    mod property_reaction;
}
