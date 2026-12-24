use loom_render::{Vec2, Vec3};
use plush_sewn::pattern::{Area, Bone, Build, Edge, FaceMarks, Patch, Piece};
use plush_sewn::{Fabric, Pattern, dye};

/// Low and wide, all in smooth felt, with a mouth from side to side and eyes on top.
pub fn pattern() -> Pattern {
    let build = Build {
        head: Vec3::new(0.86, 0.46, 0.62),
        torso: Vec3::new(0.70, 0.50, 0.56),
        sunk: 0.22,
        arm: [0.36, 0.070, 0.085],
        leg: [0.17, 0.110, 0.085],
        foot: Vec3::new(0.30, 0.10, 0.36),
        square: 0.0,
    };
    let (skin, belly, dark) = (dye(0x006f_9a4a), dye(0x00e6_dc9c), dye(0x003f_5f35));
    let mut toy = build
        .pattern(Fabric::FELT.dyed(skin))
        .sewn(dye(0x002f_4a2a));
    let bump = Vec3::new(0.215, 0.215, 0.04);
    toy = toy.with([Piece::ball(Bone::Head, bump, Vec3::splat(0.24)).blend(0.05)]);
    let front = Patch::belly(
        &toy,
        Fabric::FELT.dyed(belly),
        [0.70, 0.86],
        Edge::Sewn(dark),
    );
    toy = toy
        .patched(chin(belly))
        .patched([front])
        .patched(spots(dark));
    mark(&mut toy.face);
    toy.weight = 0.45;
    toy
}

fn chin(pale: [f32; 3]) -> [Patch; 1] {
    let chin = Area::Blob {
        bone: Bone::Head,
        at: Vec3::new(0.0, -0.21, 0.16),
        size: Vec3::new(0.84, 0.26, 0.60),
    };
    [Patch {
        area: chin,
        stuff: Fabric::FELT.dyed(pale),
        edge: Edge::Soft(0.03),
    }]
}

fn spots(dark: [f32; 3]) -> [Patch; 2] {
    let back = Area::Both(
        Box::new(Area::Spots {
            bone: Bone::Hips,
            gap: 0.19,
            share: 0.55,
        }),
        Box::new(Area::Blob {
            bone: Bone::Hips,
            at: Vec3::new(0.0, 0.08, -0.34),
            size: Vec3::new(1.2, 1.0, 0.6),
        }),
    );
    let crown = Area::Both(
        Box::new(Area::Spots {
            bone: Bone::Head,
            gap: 0.17,
            share: 0.5,
        }),
        Box::new(Area::Blob {
            bone: Bone::Head,
            at: Vec3::new(0.0, 0.16, -0.24),
            size: Vec3::new(1.0, 0.44, 0.52),
        }),
    );
    [back, crown].map(|area| Patch {
        area,
        stuff: Fabric::FELT.dyed(dark),
        edge: Edge::Cut,
    })
}

fn mark(face: &mut FaceMarks) {
    face.eye.at = Vec2::new(0.225, 0.215);
    face.eye.size = 0.115;
    face.eye.backing = Some((Fabric::FELT.dyed(dye(0x00f4_ecd2)), 1.45));
    face.brow = None;
    face.nose = None;
    if let Some(mouth) = &mut face.mouth {
        (mouth.at, mouth.width, mouth.smile) = (Vec2::new(0.0, -0.045), 0.52, 0.055);
        (mouth.open, mouth.cleft, mouth.thread) = (0.13, 0.0, 0.008);
    }
    if let Some(blush) = &mut face.blush {
        blush.at = Vec2::new(0.29, -0.03);
        blush.colour = dye(0x00c9_9a4c);
    }
}
