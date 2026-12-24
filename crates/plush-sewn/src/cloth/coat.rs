use loom_render::Vec3;

use super::cut::{Cut, Garment, Hung, Past};
use crate::form::tape::Fit;
use crate::pattern::Bone;
use crate::stuff::Stuff;

const CUT: Cut = Cut {
    name: "coat",
    lift: 0.038,
    on: &[Bone::Hips, Bone::Arm, Bone::Fore, Bone::Leg],
    usual: [0.66, 0.84, 0.30],
    lined: true,
    hung: Some(Hung {
        span: [0.17, std::f32::consts::TAU - 0.17],
        columns: 13,
        collar: false,
    }),
    past: Some(past),
    ..Cut::PLAIN
};

impl Garment {
    /// A coat open down the front.
    #[must_use]
    pub const fn coat(stuff: Stuff) -> Self {
        Self::of(&CUT, stuff)
    }
}

fn past(fit: &Fit, own: &Garment, p: Vec3) -> Past {
    let tape = fit.tape;
    let gap = 0.05 * tape.unit + 0.10 * (p.y - tape.waist).max(0.0);
    let ahead = p.z - fit.field.frame(Bone::Hips).w_axis.z;
    let shirt = super::tunic::shirt(fit, own, p, 0.045);
    Past {
        open: shirt.open.max((gap - p.x).min(ahead)),
        ..shirt
    }
}

#[cfg(test)]
mod tests {
    use super::super::cut::hides;
    use super::*;
    use crate::stuff::Fabric;

    #[test]
    fn it_leaves_the_front_open() {
        let own = Garment::coat(Fabric::FELT.dyed([0.5; 3]));
        assert!(hides(own, Bone::Hips) > 0.2);
        assert!(hides(own, Bone::Hips) < hides(Garment::tunic(own.stuff), Bone::Hips));
    }
}
