use loom_render::Vec3;

use super::cut::{Cut, Garment, Past};
use crate::form::field::joined;
use crate::form::solid::ellipsoid;
use crate::form::tape::Fit;
use crate::pattern::Bone;
use crate::pattern::Form;
use crate::stuff::Stuff;

const CUT: Cut = Cut {
    name: "hood",
    lift: 0.040,
    smooth: 0.085,
    on: &[Bone::Head, Bone::Hips, Bone::Arm],
    lined: true,
    shape,
    past: Some(past),
    keeps: Some(crease),
    rim: Some(0.024),
    mantle: Some(&[Bone::Hips, Bone::Arm]),
    ..Cut::PLAIN
};

const SOFT: f32 = 0.05;

impl Garment {
    /// A hood over the head and shoulders, open round the face, with room for ears.
    #[must_use]
    pub const fn hood(stuff: Stuff) -> Self {
        Self::of(&CUT, stuff)
    }
}

fn shape(fit: &Fit, p: Vec3, d: f32) -> f32 {
    let skull = fit.tape.shape.head.skull;
    let q = fit.tape.head.transform_point3(p);
    let point = Form::Bar {
        to: skull * Vec3::new(0.0, 0.05, -0.36),
        from: skull.x * 0.24,
        end: skull.x * 0.055,
    };
    let from = skull * Vec3::new(0.0, 0.22, -0.26);
    joined(d, point.distance(q - from), 0.10 * fit.tape.unit)
}

fn past(fit: &Fit, own: &Garment, p: Vec3) -> Past {
    let unit = fit.tape.unit;
    let q = fit.tape.head.transform_point3(p);
    let [middle, wide, high] = fit.tape.face;
    let off = ellipsoid(
        Vec3::new(q.x, q.y - middle, 0.0),
        Vec3::new(wide, high, 1.0),
    );
    let skull = fit.tape.shape.head.skull;
    let back = 0.08 * skull.z;
    let crown = (q.y - 0.19 * skull.y).max(back);
    let face = joined(-off, q.z - crown, SOFT * unit);
    let eye = fit.tape.eye;
    let round = eye.z * 1.22 + 0.010 * unit - (q.x - eye.x).hypot(q.y - eye.y);
    let eyes = joined(round, q.z - back, SOFT * unit);
    let face = -joined(-face, -eyes, SOFT * unit);
    let mantle = fit.off_head(p) - (0.08 + 0.14 * own.length) * unit;
    Past::open(face.max(mantle.min(-q.y)).max(fit.ears(p, 0.014)))
}

fn crease(fit: &Fit, p: Vec3) -> bool {
    let body = fit.away(p, &[Bone::Hips, Bone::Arm]);
    fit.off_head(p).max(body) < 0.10 * fit.tape.unit
}

#[cfg(test)]
mod tests {
    use super::super::cut::hides;
    use super::*;
    use crate::stuff::Fabric;

    #[test]
    fn it_covers_the_head_but_not_the_face_or_paws() {
        let own = Garment::hood(Fabric::FELT.dyed([0.5; 3]));
        assert!(hides(own, Bone::Head) > 0.3 && hides(own, Bone::Head) < 0.9);
        assert!(hides(own, Bone::Fore) + hides(own, Bone::Leg) < 0.01);
    }
}
