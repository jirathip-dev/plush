use loom_render::Vec3;

use super::cut::{Cut, Garment, Past};
use crate::form::tape::Fit;
use crate::pattern::Bone;
use crate::stuff::Stuff;

const CUT: Cut = Cut {
    name: "breastplate",
    lift: 0.034,
    smooth: 0.06,
    stiff: Some(Bone::Hips),
    past: Some(past),
    ..Cut::PLAIN
};

impl Garment {
    /// A stiff plate from the neck to the waist, with room for the arms.
    #[must_use]
    pub const fn breastplate(stuff: Stuff) -> Self {
        Self::of(&CUT, stuff)
    }
}

fn past(fit: &Fit, _: &Garment, p: Vec3) -> Past {
    let unit = fit.tape.unit;
    let arms = 0.052 * unit - fit.away(p, &[Bone::Arm, Bone::Fore]);
    let low = fit.tape.waist + 0.015 * unit - p.y;
    Past::open(fit.neck(p, 0.055).max(arms).max(low))
}

#[cfg(test)]
mod tests {
    use super::super::cut::hides;
    use super::*;
    use crate::stuff::Fabric;

    #[test]
    fn it_covers_the_chest_and_leaves_the_arms() {
        let own = Garment::breastplate(Fabric::FELT.dyed([0.5; 3]));
        assert!(hides(own, Bone::Hips) > 0.1);
        assert!(hides(own, Bone::Arm) < 0.01);
    }
}
