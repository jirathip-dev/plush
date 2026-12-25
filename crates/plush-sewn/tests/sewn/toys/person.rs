use loom_render::{Vec2, Vec3};
use plush_sewn::pattern::{Build, Hair, Human};
use plush_sewn::{Fabric, Pattern, dye};

/// A smooth moulded doll of a person, two and a half heads tall, with short combed hair.
pub fn pattern() -> Pattern {
    let build = Build {
        head: Vec3::new(0.60, 0.56, 0.55),
        torso: Vec3::new(0.40, 0.50, 0.32),
        sunk: 0.10,
        arm: [0.36, 0.062, 0.058],
        leg: [0.32, 0.086, 0.072],
        foot: Vec3::new(0.16, 0.12, 0.25),
        square: 0.0,
    };
    let mut toy = build
        .pattern(Fabric::VINYL.dyed(dye(0x00ec_b48e)))
        .human(&Human::default())
        .haired(Hair::short(Fabric::VINYL.dyed(dye(0x006a_3f28))));
    toy.face.eye.at = Vec2::new(0.115, -0.005);
    toy.face.eye.colour = dye(0x0033_2320);
    if let Some(brow) = &mut toy.face.brow {
        brow.colour = dye(0x005a_3622);
        brow.at.y = 0.105;
    }
    toy.weight = 0.3;
    toy
}
