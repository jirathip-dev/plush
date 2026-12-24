use loom_render::Vec3;

use super::cut::{Cut, Garment, Hung, Past};
use crate::form::tape::Fit;
use crate::pattern::Bone;
use crate::stuff::Stuff;

const CUT: Cut = Cut {
    name: "tunic",
    lift: 0.021,
    on: &[Bone::Hips, Bone::Arm, Bone::Fore, Bone::Leg],
    usual: [0.42, 0.62, 0.34],
    hung: Some(SKIRT),
    past: Some(past),
    ..Cut::PLAIN
};

impl Garment {
    /// A shirt with sleeves and a short skirt below the waist.
    #[must_use]
    pub const fn tunic(stuff: Stuff) -> Self {
        Self::of(&CUT, stuff)
    }
}

pub(super) const SKIRT: Hung = Hung {
    span: [0.0, std::f32::consts::TAU],
    columns: 12,
    collar: false,
};

fn past(fit: &Fit, own: &Garment, p: Vec3) -> Past {
    shirt(fit, own, p, 0.030)
}

pub(super) fn shirt(fit: &Fit, own: &Garment, p: Vec3, neck: f32) -> Past {
    let (tape, arm) = (fit.tape, fit.armward(p));
    let cuff = fit.along_arm(p) - own.sleeve * tape.reach - 0.01 * tape.unit;
    Past {
        open: fit.neck(p, neck).max(cuff.min(arm)),
        join: (tape.waist - 0.02 * tape.unit - p.y).min(-arm),
    }
}

#[cfg(test)]
mod tests {
    use super::super::cut::hides;
    use super::*;
    use crate::stuff::Fabric;

    #[test]
    fn it_covers_the_chest_and_not_the_head_or_feet() {
        let own = Garment::tunic(Fabric::FELT.dyed([0.5; 3]));
        assert!(hides(own, Bone::Hips) > 0.3 && hides(own, Bone::Arm) > 0.5);
        assert!(hides(own, Bone::Head) + hides(own, Bone::Foot) < 0.01);
    }
}
