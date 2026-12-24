use loom_render::Vec3;

use super::cut::{Cut, Garment, Past};
use crate::count::mix;
use crate::form::tape::Fit;
use crate::pattern::Bone;
use crate::stuff::Stuff;

const CUT: Cut = Cut {
    name: "trousers",
    lift: 0.012,
    on: &[Bone::Hips, Bone::Leg, Bone::Shin],
    usual: [0.94, 0.0, 0.0],
    past: Some(past),
    ..Cut::PLAIN
};

impl Garment {
    /// Trousers to the ankle.
    #[must_use]
    pub const fn trousers(stuff: Stuff) -> Self {
        Self::of(&CUT, stuff)
    }
}

fn past(fit: &Fit, own: &Garment, p: Vec3) -> Past {
    let tape = fit.tape;
    let end = mix(tape.hip, tape.ankle, own.length) + 0.02 * tape.unit;
    Past {
        open: end - p.y,
        join: p.y - tape.waist - 0.05 * tape.unit,
    }
}

#[cfg(test)]
mod tests {
    use super::super::cut::hides;
    use super::*;
    use crate::stuff::Fabric;

    #[test]
    fn they_cover_the_legs_and_not_the_feet_or_arms() {
        let own = Garment::trousers(Fabric::FELT.dyed([0.5; 3]));
        assert!(hides(own, Bone::Leg) > 0.6);
        assert!(hides(own, Bone::Foot) + hides(own, Bone::Arm) < 0.01);
    }
}
