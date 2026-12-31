use crate::face::FACE;
use crate::form::joints::{BODY, bone_of};
use crate::pattern::Bone;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Limb(Bone, bool);

impl Limb {
    pub(super) fn of(bone: Bone, right: bool) -> Self {
        let whole = match bone.whole() {
            Bone::Foot => Bone::Leg,
            own => own,
        };
        Self(whole, right && whole.paired())
    }

    pub(super) fn under(self) -> Self {
        match self {
            Self(Bone::Ear, _) => Self(Bone::Head, false),
            own => own,
        }
    }

    pub(super) fn has(self, joint: usize) -> bool {
        Self::moving(joint).map_or(self.0 == Bone::Hips, |own| own == self)
    }

    pub(super) fn moving(joint: usize) -> Option<Self> {
        let (bone, right) = bone_of(joint).unwrap_or((Bone::Head, false));
        (joint < BODY + FACE).then(|| Self::of(bone, right))
    }

    pub(super) fn hung_over(self) -> bool {
        matches!(self.0, Bone::Hips | Bone::Leg | Bone::Tail)
    }
}
