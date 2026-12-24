use loom_render::Vec3;

use super::cut::{Cut, Garment, Past};
use crate::form::tape::Fit;
use crate::pattern::Bone;
use crate::stuff::Stuff;

const HALF: f32 = 0.044;

const CUT: Cut = Cut {
    name: "belt",
    lift: 0.056,
    clear: 0.030,
    cell: HALF * 1.2,
    smooth: 0.06,
    on: &[Bone::Hips, Bone::Leg],
    past: Some(past),
    ..Cut::PLAIN
};

impl Garment {
    /// A belt round the waist.
    #[must_use]
    pub const fn belt(stuff: Stuff) -> Self {
        Self::of(&CUT, stuff)
    }
}

fn past(fit: &Fit, _: &Garment, p: Vec3) -> Past {
    Past::open((p.y - fit.tape.waist).abs() - HALF * fit.tape.unit)
}

#[cfg(test)]
mod tests {
    use super::super::cut::hides;
    use super::*;
    use crate::stuff::Fabric;

    #[test]
    fn it_is_a_narrow_band() {
        let own = Garment::belt(Fabric::FELT.dyed([0.5; 3]));
        assert!(hides(own, Bone::Hips) < 0.2 && hides(own, Bone::Arm) < 0.01);
    }
}
