use super::cut::{Cut, Garment};
use crate::pattern::Bone;
use crate::stuff::Stuff;

const CUT: Cut = Cut {
    name: "robe",
    lift: 0.024,
    on: &[Bone::Hips, Bone::Arm, Bone::Fore, Bone::Leg],
    usual: [0.94, 0.86, 0.34],
    hung: Some(super::tunic::SKIRT),
    past: Some(|fit, own, p| super::tunic::shirt(fit, own, p, 0.030)),
    ..Cut::PLAIN
};

impl Garment {
    /// A gown with a long flared skirt.
    #[must_use]
    pub const fn robe(stuff: Stuff) -> Self {
        Self::of(&CUT, stuff)
    }
}

#[cfg(test)]
mod tests {
    use super::super::cut::hides;
    use super::*;
    use crate::stuff::Fabric;

    #[test]
    fn it_covers_the_arms_and_not_the_head() {
        let own = Garment::robe(Fabric::FELT.dyed([0.5; 3]));
        assert!(hides(own, Bone::Fore) > 0.2);
        assert!(hides(own, Bone::Head) < 0.01);
    }
}
