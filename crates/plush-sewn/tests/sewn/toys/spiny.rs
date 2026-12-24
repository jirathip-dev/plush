use loom_render::Vec3;
use plush_sewn::pattern::{Build, Snout, Spines};
use plush_sewn::{Fabric, Pattern, dye};

/// Small and round, felt spines over its back.
pub fn pattern() -> Pattern {
    let build = Build {
        head: Vec3::new(0.48, 0.42, 0.44),
        torso: Vec3::new(0.50, 0.50, 0.48),
        sunk: 0.24,
        arm: [0.24, 0.058, 0.062],
        leg: [0.13, 0.075, 0.068],
        foot: Vec3::new(0.15, 0.10, 0.21),
        square: 0.0,
    };
    let toy = build.pattern(Fabric::CORDUROY.dyed(dye(0x00d8_b58c)));
    toy.snout(&Snout {
        size: Vec3::new(0.18, 0.15, 0.22),
        drop: 0.05,
        out: 0.7,
        stuff: None,
    })
    .spines(&Spines {
        length: 0.13,
        round: 0.046,
        count: [26, 18],
        stuff: Fabric::FELT.dyed(dye(0x0052_3a30)),
    })
    .sewn(dye(0x006a_4a32))
}
