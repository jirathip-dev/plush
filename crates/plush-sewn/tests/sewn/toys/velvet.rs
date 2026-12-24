use loom_render::{Vec2, Vec3};
use plush_sewn::pattern::{Build, Ears, Edge, NoseMark, Patch, Snout, Tail};
use plush_sewn::{Fabric, Pattern, dye};

/// Tall and slim, in a short nap, with great ears.
pub fn pattern() -> Pattern {
    let build = Build {
        head: Vec3::new(0.50, 0.50, 0.50),
        torso: Vec3::new(0.40, 0.66, 0.36),
        sunk: 0.10,
        arm: [0.50, 0.066, 0.075],
        leg: [0.44, 0.088, 0.075],
        foot: Vec3::new(0.17, 0.13, 0.38),
        square: 0.0,
    };
    let (coat, pale) = (dye(0x00a9_a4b4), dye(0x00f1_dfdc));
    let mut toy = build
        .pattern(Fabric::VELVET.dyed(coat))
        .ears(&Ears {
            size: Vec3::new(0.19, 0.62, 0.10),
            spread: 24.0,
            lean: 10.0,
            back: 0.12,
            point: 0.55,
            fold: 0.0,
            inner: Some(Fabric::VELVET.dyed(dye(0x00e8_b7b2))),
        })
        .snout(&Snout {
            size: Vec3::new(0.23, 0.16, 0.16),
            drop: 0.07,
            out: 0.5,
            stuff: Some(Fabric::VELVET.dyed(pale)),
        })
        .tail(&Tail {
            length: 0.12,
            round: [0.06, 0.085, 0.08],
            curl: 30.0,
            flat: 1.0,
            tip: Some(Fabric::SHAGGY.dyed(pale)),
        });
    let belly = Patch::belly(&toy, Fabric::VELVET.dyed(pale), [0.62, 0.70], Edge::Cut);
    toy = toy.patched([belly]);
    toy.face.eye.at = Vec2::new(0.135, 0.035);
    toy.face.eye.size = 0.092;
    toy.face.nose = toy.face.nose.map(|_| NoseMark {
        at: Vec2::new(0.0, -0.035),
        size: Vec3::new(0.055, 0.04, 0.035),
        stuff: Fabric::GLOSS.dyed(dye(0x00b8_6a72)),
    });
    if let Some(mouth) = &mut toy.face.mouth {
        (mouth.at, mouth.width, mouth.cleft) = (Vec2::new(0.0, -0.105), 0.085, 0.045);
    }
    toy.weight = 0.15;
    toy
}
