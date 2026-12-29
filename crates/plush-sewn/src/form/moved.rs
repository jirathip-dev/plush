use loom_render::Mat4;

use super::joints::{Frames, Link, RUNGS, bone_of, joint};
use crate::pattern::Bone;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Part {
    Bone(Bone, bool),
    Rung(Link, bool, usize),
}

impl Part {
    pub(crate) fn of(slot: usize) -> Option<Self> {
        let (bone, right) = bone_of(slot)?;
        if joint(bone, right) == slot {
            return (bone.whole() != Bone::Wing).then_some(Self::Bone(bone, right));
        }
        let steps = (1..RUNGS).flat_map(|rung| {
            Link::ALL
                .into_iter()
                .flat_map(move |link| [false, true].map(|right| (link, right, rung)))
        });
        let mut steps = steps.filter(|(link, ..)| link.ends().1.whole() != Bone::Wing);
        let own = steps.find(|(link, right, rung)| link.rung(*right, *rung) == slot);
        own.map(|(link, right, rung)| Self::Rung(link, right, rung))
    }
}

impl Frames {
    pub(crate) fn moved(&self, rest: &Self, part: Part) -> Mat4 {
        let own = |bone, right| self.bone(bone, right) * rest.bone(bone, right).inverse();
        match part {
            Part::Bone(bone, right) => own(bone, right),
            Part::Rung(link, right, rung) => {
                let (parent, child) = link.ends();
                let ends = [own(parent, right), own(child, right)];
                self.between(rest, (link, right), ends, rung)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::form::joints::BODY;
    use crate::pattern::Build;
    use crate::stuff::Fabric;
    use plush_loom::Look;
    use plushspec::PlushRigPose;

    #[cfg(not(target_family = "wasm"))]
    mod property_moved;

    #[test]
    fn a_joint_moves_alone_as_it_does_in_the_whole_palette() {
        let pattern = Build::default().pattern(Fabric::VELVET.dyed([0.5; 3]));
        let pose = PlushRigPose {
            lean: 12.0,
            head: [8.0, -20.0, 5.0],
            elbow_r: 40.0,
            knee_l: 30.0,
            tail: 9.0,
            ..PlushRigPose::default()
        };
        let rest = Frames::rest(&pattern);
        let now = Frames::of(&pattern, &pose, &Look::default());
        let palette = now.palette(&rest);
        assert_eq!(palette.len(), BODY);
        let parts = || (0..=BODY).map(Part::of);
        for (whole, part) in palette.iter().zip(parts()) {
            if let Some(part) = part {
                assert_eq!(*whole, now.moved(&rest, part), "{part:?}");
            }
        }
        assert_eq!(parts().flatten().count(), BODY - 4 - 4 * (RUNGS - 1));
    }
}
