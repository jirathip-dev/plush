use loom_render::Vec3;

use super::cut::{Cut, Garment, Past};
use crate::count::{mix, step};
use crate::form::tape::Fit;
use crate::pattern::Bone;
use crate::stuff::Stuff;

const CUT: Cut = Cut {
    name: "helm",
    lift: 0.030,
    smooth: 0.03,
    on: &[Bone::Head],
    stiff: Some(Bone::Head),
    past: Some(past),
    ..Cut::PLAIN
};

impl Garment {
    /// A stiff open helm to the brows, with room for ears.
    #[must_use]
    pub const fn helm(stuff: Stuff) -> Self {
        Self::of(&CUT, stuff)
    }
}

fn past(fit: &Fit, _: &Garment, p: Vec3) -> Past {
    let (tape, skull) = (fit.tape, fit.tape.shape.head.skull);
    let q = tape.head.transform_point3(p);
    let ahead = step(-0.02, 0.20, q.z / skull.z);
    let line = mix(-0.14 * skull.y, tape.brow, ahead);
    Past::open((line - q.y).max(fit.ears(p, 0.020)))
}

#[cfg(test)]
mod tests {
    use super::super::cut::hides;
    use super::*;
    use crate::stuff::Fabric;

    #[test]
    fn it_covers_the_crown_alone() {
        let own = Garment::helm(Fabric::FELT.dyed([0.5; 3]));
        assert!(hides(own, Bone::Head) > 0.15 && hides(own, Bone::Head) < 0.7);
        assert!(hides(own, Bone::Ear) + hides(own, Bone::Hips) < 0.01);
    }
}
