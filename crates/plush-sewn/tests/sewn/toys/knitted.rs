use loom_render::{Vec2, Vec3};
use plush_sewn::pattern::{Area, Bone, Build, Ears, Edge, EyeKind, Patch, Tail};
use plush_sewn::{Fabric, Pattern, dye};

/// Tiny and big-headed, knitted in striped yarn with button eyes.
pub fn pattern() -> Pattern {
    let build = Build {
        head: Vec3::new(0.52, 0.46, 0.46),
        torso: Vec3::new(0.36, 0.36, 0.32),
        sunk: 0.10,
        arm: [0.24, 0.060, 0.066],
        leg: [0.15, 0.076, 0.072],
        foot: Vec3::new(0.15, 0.11, 0.21),
        square: 0.25,
    };
    let (yarn, cream, thread) = (dye(0x00d9_8a3d), dye(0x00f3_e3c3), dye(0x0068_3a22));
    let mut toy = build
        .pattern(Fabric::KNIT.dyed(yarn))
        .ears(&Ears {
            size: Vec3::new(0.21, 0.20, 0.07),
            spread: 48.0,
            lean: 30.0,
            back: 0.0,
            point: 0.0,
            fold: 0.0,
            inner: Some(Fabric::FELT.dyed(dye(0x00f0_b7a0))),
        })
        .tail(&Tail {
            length: 0.36,
            round: [0.046, 0.044, 0.040],
            curl: 110.0,
            flat: 1.0,
            tip: None,
        })
        .sewn(thread);
    toy = toy.patched(patches(cream, thread));
    toy.face.eye.at = Vec2::new(0.125, 0.035);
    toy.face.eye.size = 0.092;
    toy.face.eye.kind = EyeKind::Button;
    toy.face.eye.colour = dye(0x0031_4a5c);
    if let Some(nose) = &mut toy.face.nose {
        nose.size = Vec3::new(0.075, 0.05, 0.04);
        nose.stuff = Fabric::FELT.dyed(dye(0x0093_3f35));
    }
    toy.weight = 0.0;
    toy
}

fn patches(cream: [f32; 3], thread: [f32; 3]) -> [Patch; 4] {
    let bands = Area::Stripes {
        bone: Bone::Hips,
        along: Vec3::Y,
        gap: 0.12,
        share: 0.45,
    };
    let rings = Area::Stripes {
        bone: Bone::Tail,
        along: Vec3::Z,
        gap: 0.09,
        share: 0.5,
    };
    let muzzle = Area::Blob {
        bone: Bone::Head,
        at: Vec3::new(0.0, -0.08, 0.20),
        size: Vec3::new(0.26, 0.20, 0.26),
    };
    let cream = Fabric::KNIT.dyed(cream);
    [
        Patch {
            area: bands,
            stuff: cream,
            edge: Edge::Cut,
        },
        Patch {
            area: rings,
            stuff: cream,
            edge: Edge::Cut,
        },
        Patch::whole(Bone::Foot, cream, Edge::Cut),
        Patch {
            area: muzzle,
            stuff: Fabric::FELT.dyed(cream.colour),
            edge: Edge::Sewn(thread),
        },
    ]
}
