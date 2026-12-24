use loom_render::Vec3;

use super::cut::{Cut, Garment, Hung, Past};
use crate::form::tape::Fit;
use crate::pattern::Bone;
use crate::stuff::Stuff;

const CUT: Cut = Cut {
    name: "cape",
    lift: 0.046,
    on: &[Bone::Hips, Bone::Arm, Bone::Fore, Bone::Leg],
    usual: [0.86, 0.0, 0.30],
    hung: Some(Hung {
        span: [1.75, std::f32::consts::TAU - 1.75],
        columns: 7,
        collar: true,
    }),
    past: Some(past),
    ..Cut::PLAIN
};

impl Garment {
    /// A cape from a collar down the back.
    #[must_use]
    pub const fn cape(stuff: Stuff) -> Self {
        Self::of(&CUT, stuff)
    }
}

fn past(fit: &Fit, _: &Garment, p: Vec3) -> Past {
    let reach = fit.off_head(p) - 0.115 * fit.tape.unit;
    Past::open(fit.neck(p, 0.035).max(reach))
}

#[cfg(test)]
mod tests {
    use super::super::cut::hides;
    use super::*;
    use crate::stuff::Fabric;

    #[test]
    fn its_collar_hides_little() {
        let own = Garment::cape(Fabric::FELT.dyed([0.5; 3]));
        assert!(hides(own, Bone::Hips) < 0.3 && hides(own, Bone::Leg) < 0.01);
    }
}
