use loom_render::{Vec2, Vec3};
use plush_sewn::pattern::{Beak, Bone, Build, Edge, Patch, Piece, Tail, Wings};
use plush_sewn::{Fabric, Pattern, dye};

/// Round and winged, in feathered felt, with a beak.
pub fn pattern() -> Pattern {
    let build = Build {
        head: Vec3::new(0.60, 0.56, 0.56),
        torso: Vec3::new(0.62, 0.72, 0.60),
        sunk: 0.30,
        arm: [0.24, 0.055, 0.050],
        leg: [0.20, 0.060, 0.045],
        foot: Vec3::new(0.24, 0.07, 0.28),
        square: 0.0,
    };
    let (blue, pale, horn) = (dye(0x003f_6f8c), dye(0x00ee_e2c8), dye(0x00e0_9a35));
    let mut toy = build
        .pattern(Fabric::VELVET.dyed(blue))
        .beak(&Beak {
            size: Vec3::new(0.20, 0.13, 0.21),
            drop: 0.05,
            stuff: Fabric::FELT.dyed(horn),
        })
        .tail(&Tail {
            length: 0.30,
            round: [0.07, 0.075, 0.05],
            curl: -14.0,
            flat: 0.35,
            tip: None,
        })
        .wings(&Wings {
            span: 0.66,
            chord: 0.30,
            thick: 0.07,
            feathers: 5,
            stuff: Fabric::FELT.dyed(dye(0x002b_4f69)),
        });
    let tuft = [-0.5_f32, 0.0, 0.5].map(|t| {
        let to = Vec3::new(t * 0.10, 0.16 - 0.04 * t.abs(), -0.05);
        let bar = Piece::bar(
            Bone::Head,
            Vec3::new(t * 0.05, 0.26, 0.0),
            to,
            [0.028, 0.034],
        );
        Piece { pair: false, ..bar }
            .flat(0.6)
            .blend(0.012)
            .loose(Fabric::VELVET.dyed(blue))
    });
    toy = toy.with(tuft);
    let belly = Patch::belly(&toy, Fabric::VELVET.dyed(pale), [0.72, 0.84], Edge::Cut);
    let mut face = Patch::mask(&toy, pale, 0.16, [0.42, 0.46]);
    face.stuff.fabric = Fabric::VELVET;
    let legs =
        [Bone::Shin, Bone::Foot].map(|bone| Patch::whole(bone, Fabric::FELT.dyed(horn), Edge::Cut));
    toy = toy.patched([belly, face]).patched(legs);
    toy.face.eye.at = Vec2::new(0.155, 0.075);
    toy.face.eye.size = 0.10;
    if let Some(brow) = &mut toy.face.brow {
        brow.at = Vec2::new(0.155, 0.17);
    }
    toy.weight = 0.35;
    toy
}
