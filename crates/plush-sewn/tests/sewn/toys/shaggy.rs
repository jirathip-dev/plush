use loom_render::{Vec2, Vec3};
use plush_sewn::pattern::{Area, Bone, Build, Ears, Edge, FaceMarks, Patch, Snout, Tail};
use plush_sewn::{Fabric, Pattern, dye};

/// Big and stout, in long fur.
pub fn pattern() -> Pattern {
    let build = Build {
        head: Vec3::new(0.80, 0.68, 0.68),
        torso: Vec3::new(0.98, 0.98, 0.84),
        sunk: 0.24,
        arm: [0.54, 0.150, 0.155],
        leg: [0.30, 0.185, 0.165],
        foot: Vec3::new(0.35, 0.21, 0.44),
        square: 0.0,
    };
    let (coat, pale) = (dye(0x0076_5138), dye(0x00d9_b88c));
    let mut toy = build
        .pattern(Fabric::SHAGGY.dyed(coat))
        .ears(&Ears {
            size: Vec3::new(0.21, 0.21, 0.10),
            spread: 44.0,
            lean: 26.0,
            back: 0.05,
            point: 0.0,
            fold: 0.0,
            inner: Some(Fabric::VELVET.dyed(pale)),
        })
        .snout(&Snout {
            size: Vec3::new(0.37, 0.27, 0.26),
            drop: 0.09,
            out: 0.62,
            stuff: None,
        })
        .tail(&Tail {
            length: 0.13,
            round: [0.09, 0.10, 0.09],
            curl: 20.0,
            flat: 1.0,
            tip: None,
        });
    let muzzle = Patch {
        area: Area::Blob {
            bone: Bone::Head,
            at: Vec3::new(0.0, -0.10, 0.42),
            size: Vec3::new(0.44, 0.33, 0.36),
        },
        stuff: Fabric::VELVET.dyed(pale),
        edge: Edge::Cut,
    };
    let belly = Patch::belly(
        &toy,
        Fabric::SHAGGY.dyed(dye(0x00b0_8557)),
        [0.62, 0.66],
        Edge::Soft(0.05),
    );
    toy = toy.patched([muzzle, belly]);
    mark(&mut toy.face);
    toy.weight = 0.95;
    toy
}

fn mark(face: &mut FaceMarks) {
    face.eye.at = Vec2::new(0.165, 0.055);
    face.eye.size = 0.095;
    if let Some(nose) = &mut face.nose {
        (nose.at, nose.size) = (Vec2::new(0.0, -0.035), Vec3::new(0.145, 0.10, 0.09));
    }
    if let Some(mouth) = &mut face.mouth {
        (mouth.at, mouth.width, mouth.cleft) = (Vec2::new(0.0, -0.165), 0.17, 0.09);
    }
}
