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
        if joint >= BODY + FACE {
            return self.0 == Bone::Hips;
        }
        let own = bone_of(joint).unwrap_or((Bone::Head, false));
        Self::of(own.0, own.1) == self
    }
}
