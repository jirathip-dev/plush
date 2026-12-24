use loom_render::Vec3;

use super::cut::{Cut, Garment, Past};
use crate::count::mix;
use crate::form::tape::Fit;
use crate::pattern::Bone;
use crate::stuff::Stuff;

const CUT: Cut = Cut {
    name: "boots",
    lift: 0.026,
    smooth: 0.02,
    on: &[Bone::Leg, Bone::Shin, Bone::Foot],
    usual: [0.52, 0.0, 0.0],
    shape: |fit, p, d| d.max(-0.006 * fit.tape.unit - fit.over_sole(p)),
    past: Some(past),
    band: Some(|fit, p| fit.over_sole(p) - 0.024 * fit.tape.unit),
    ..Cut::PLAIN
};

impl Garment {
    /// A pair of boots with soles.
    #[must_use]
    pub const fn boots(stuff: Stuff) -> Self {
        Self::of(&CUT, stuff)
    }
}

fn past(fit: &Fit, own: &Garment, p: Vec3) -> Past {
    let tape = fit.tape;
    let top = mix(tape.ankle, tape.hip, own.length).max(tape.ankle + 0.03 * tape.unit);
    Past::open(p.y - top)
}

#[cfg(test)]
mod tests {
    use super::super::cut::hides;
    use super::*;
    use crate::stuff::Fabric;

    #[test]
    fn they_cover_the_feet_and_not_the_body() {
        let own = Garment::boots(Fabric::FELT.dyed([0.5; 3]));
        assert!(hides(own, Bone::Foot) > 0.7);
        assert!(hides(own, Bone::Hips) < 0.01);
    }
}
