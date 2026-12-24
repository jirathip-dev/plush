use super::cut::{Cut, Garment};
use crate::pattern::Bone;
use crate::stuff::Stuff;

const CUT: Cut = Cut {
    name: "skirt",
    lift: 0.024,
    on: &[Bone::Hips, Bone::Leg],
    usual: [0.42, 0.0, 0.36],
    hung: Some(super::tunic::SKIRT),
    ..Cut::PLAIN
};

impl Garment {
    /// A skirt or kilt alone.
    #[must_use]
    pub const fn skirt(stuff: Stuff) -> Self {
        Self::of(&CUT, stuff)
    }
}

#[cfg(test)]
mod tests {
    use super::super::cut::hides;
    use super::*;
    use crate::stuff::Fabric;

    #[test]
    fn it_only_hangs_and_hides_no_body() {
        let own = Garment::skirt(Fabric::FELT.dyed([0.5; 3]));
        assert!(hides(own, Bone::Hips) < 0.01);
    }
}
