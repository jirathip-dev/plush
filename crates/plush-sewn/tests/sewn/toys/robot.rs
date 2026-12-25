use loom_render::{Vec2, Vec3};
use plush_sewn::pattern::{Antenna, Area, Bone, Build, Edge, FaceMarks, Form, Patch, Piece};
use plush_sewn::{Fabric, Pattern, Stuff, dye};

const HEAD: Vec3 = Vec3::new(0.62, 0.48, 0.48);
const TORSO: Vec3 = Vec3::new(0.60, 0.58, 0.44);

/// A tin robot, all blocks and tubes, with lamps for eyes and an antenna on one side.
pub fn pattern() -> Pattern {
    let build = Build {
        head: HEAD,
        torso: TORSO,
        sunk: -0.10,
        arm: [0.42, 0.060, 0.062],
        leg: [0.35, 0.080, 0.074],
        foot: Vec3::new(0.23, 0.14, 0.34),
        square: 1.0,
    };
    let (red, steel) = (tin(0x00b8_4a3c), tin(0x00a9_b0b8));
    let mut toy = build.pattern(red);
    toy.rig.shoulder[0] = TORSO.x * 0.5;
    let middle = toy.shape().torso.at;
    let neck = Vec3::new(0.0, -HEAD.y * 0.55, 0.0);
    toy.pieces.iter_mut().for_each(squared);
    toy = toy
        .with([Piece::ball(Bone::Head, neck, Vec3::new(0.30, 0.24, 0.30)).blend(0.02)])
        .with(bolts(middle, steel))
        .antenna(&Antenna {
            length: 0.20,
            round: [0.013, 0.036],
            spread: -28.0,
            lean: 14.0,
            back: 0.10,
            stuff: steel,
        });
    let limbs = [Bone::Arm, Bone::Fore, Bone::Leg, Bone::Shin];
    let hands = hands(&toy, red);
    toy = toy
        .patched(limbs.map(|bone| Patch::whole(bone, steel, Edge::Cut)))
        .patched([hands, collar(neck, steel)]);
    mark(&mut toy.face, steel);
    toy.weight = 0.7;
    toy
}

fn tin(rgb: u32) -> Stuff {
    Fabric::TIN.dyed(dye(rgb))
}

fn squared(piece: &mut Piece) {
    if let (Bone::Fore | Bone::Foot, Form::Ball(size)) = (piece.bone, piece.form) {
        let round = size.min_element() * 0.30;
        piece.form = Form::Block { size, round };
        piece.blend = 0.03;
    }
}

fn hands(toy: &Pattern, stuff: Stuff) -> Patch {
    let paw = toy.shape().paw;
    let area = Area::Blob {
        bone: Bone::Fore,
        at: paw.at,
        size: paw.size * 1.7,
    };
    Patch {
        area,
        stuff,
        edge: Edge::Cut,
    }
}

fn collar(neck: Vec3, stuff: Stuff) -> Patch {
    let area = Area::Blob {
        bone: Bone::Head,
        at: neck,
        size: Vec3::new(0.40, 0.10, 0.40),
    };
    Patch {
        area,
        stuff,
        edge: Edge::Cut,
    }
}

fn bolts(middle: Vec3, steel: Stuff) -> Vec<Piece> {
    let front = |x: f32, y: f32, [wide, out]: [f32; 2], stuff: Stuff| {
        let at = middle + Vec3::new(x, y, TORSO.z * 0.5);
        let size = Vec3::new(wide, out * 2.0, wide);
        let bolt = Piece::ball(Bone::Hips, at, size);
        bolt.turned(Vec3::X * 90.0).loose(stuff)
    };
    let side = Vec3::X * HEAD.x * 0.5;
    let ear = Piece::ball(Bone::Head, side, Vec3::new(0.18, 0.08, 0.18));
    let ear = ear.turned(Vec3::NEG_Z * 90.0).loose(steel);
    let screw = Piece::bar(Bone::Head, side, Vec3::X * 0.045, [0.036, 0.034]).loose(steel);
    vec![
        front(0.22, 0.20, [0.045, 0.024], steel),
        front(0.22, -0.20, [0.045, 0.024], steel),
        front(0.0, 0.06, [0.19, 0.022], steel),
        front(0.0, 0.06, [0.13, 0.036], tin(0x00ef_e2c4)),
        ear,
        screw,
    ]
}

fn mark(face: &mut FaceMarks, steel: Stuff) {
    face.eye.at = Vec2::new(0.145, 0.045);
    face.eye.size = 0.115;
    face.eye.colour = dye(0x00ff_c65a);
    face.eye.backing = Some((steel, 1.4));
    (face.nose, face.blush) = (None, None);
    if let Some(brow) = &mut face.brow {
        (brow.at, brow.arch, brow.drop) = (Vec2::new(0.145, 0.155), 0.0, 0.0);
        (brow.length, brow.thick) = (0.13, 0.012);
    }
    if let Some(mouth) = &mut face.mouth {
        (mouth.at, mouth.width, mouth.smile) = (Vec2::new(0.0, -0.125), 0.22, 0.012);
        (mouth.open, mouth.cleft) = (0.07, 0.0);
    }
}
