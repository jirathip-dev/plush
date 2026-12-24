use loom_render::Vec3;

use super::cut::{Cut, Garment, Past};
use crate::form::tape::Fit;
use crate::pattern::Bone;
use crate::stuff::Stuff;

const CUT: Cut = Cut {
    name: "gloves",
    lift: 0.017,
    smooth: 0.02,
    on: &[Bone::Arm, Bone::Fore],
    usual: [0.42, 0.0, 0.0],
    past: Some(past),
    ..Cut::PLAIN
};

impl Garment {
    /// A pair of mittens.
    #[must_use]
    pub const fn gloves(stuff: Stuff) -> Self {
        Self::of(&CUT, stuff)
    }
}

fn past(fit: &Fit, own: &Garment, p: Vec3) -> Past {
    Past::open((1.0 - own.length) * fit.tape.reach - fit.along_arm(p))
}

#[cfg(test)]
mod tests {
    use super::super::cut::hides;
    use super::*;
    use crate::stuff::Fabric;

    #[test]
    fn they_cover_the_paws_and_not_the_shoulders() {
        let own = Garment::gloves(Fabric::FELT.dyed([0.5; 3]));
        assert!(hides(own, Bone::Fore) > 0.4);
        assert!(hides(own, Bone::Arm) < 0.2);
    }
}
