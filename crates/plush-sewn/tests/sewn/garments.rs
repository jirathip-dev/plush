use loom_render::Vec3;
use plush_sewn::{Fabric, Garment, Pattern};

const TRUNK: &[u16] = &[0];
const HEAD: &[u16] = &[1];
const SHIRT: &[u16] = &[0, 6, 7];
const PAWS: &[u16] = &[8, 9];
const SKIRT: &[u16] = &[0, 10, 11, 12, 13];
const FEET: &[u16] = &[14, 15];

/// Places on a pattern standing at rest, which the parts of the body are told apart by.
pub struct Marks {
    ankle: f32,
    waist: f32,
    chest: f32,
    trunk: Vec3,
    brow: f32,
    back: f32,
}

impl Marks {
    pub fn of(pattern: &Pattern, eyes: f32) -> Self {
        let shape = pattern.shape();
        let rig = &shape.rig;
        let [_, hips, back] = rig.hips;
        let middle = hips + shape.torso.at.y;
        Self {
            ankle: rig.hip_joint[1] + rig.knee[1] + rig.ankle[1],
            waist: middle - shape.torso.size.y * 0.14,
            chest: middle + shape.torso.size.y * 0.10,
            trunk: shape.torso.size,
            brow: eyes + shape.head.skull.y * 0.25,
            back: back + shape.torso.at.z,
        }
    }

    fn falls(&self, p: Vec3, length: f32) -> bool {
        p.y < self.waist && p.y > self.waist * (1.0 - length * 0.85)
    }
}

/// A garment and the part of the body it must cover: what bends by the joints `on` and lies in `part`.
pub struct Worn {
    pub name: &'static str,
    pub garment: Garment,
    pub on: &'static [u16],
    pub part: fn(&Marks, Vec3) -> bool,
    /// Whether it lies close enough to hide the body under it, which is then left out.
    pub hides: bool,
}

pub fn all() -> Vec<Worn> {
    let metal = Fabric::METAL.dyed([0.5; 3]);
    let own = |name, garment: fn(plush_sewn::Stuff) -> Garment, on, part| Worn {
        name,
        garment: garment(metal),
        on,
        part,
        hides: true,
    };
    let loose = |worn: Worn| Worn {
        hides: false,
        ..worn
    };
    vec![
        own("tunic", Garment::tunic, SHIRT, |at, p| {
            at.falls(p, 0.42) || p.y > at.waist && p.y < at.chest
        }),
        own("robe", Garment::robe, SHIRT, |at, p| p.y < at.chest),
        own("coat", Garment::coat, SHIRT, |at, p| {
            p.y < at.chest && (p.z < at.back || p.x.abs() > at.trunk.x * 0.25)
        }),
        own("hood", Garment::hood, HEAD, |at, p| {
            p.z < at.back && p.y > at.chest
        }),
        own("trousers", Garment::trousers, SKIRT, |at, p| {
            p.y < at.waist && p.y > at.ankle + 0.15 * (at.waist - at.ankle)
        }),
        own("boots", Garment::boots, FEET, |_, _| true),
        own("gloves", Garment::gloves, PAWS, |_, _| true),
        own("breastplate", Garment::breastplate, TRUNK, |at, p| {
            p.y > at.waist + 0.1 * at.trunk.y && p.y < at.chest && p.x.abs() < at.trunk.x * 0.3
        }),
        own("helm", Garment::helm, HEAD, |at, p| p.y > at.brow),
        loose(own("belt", Garment::belt, TRUNK, |at, p| {
            (p.y - at.waist).abs() < 0.03 * at.trunk.y
        })),
        loose(own("skirt", Garment::skirt, SKIRT, |at, p| {
            at.falls(p, 0.42)
        })),
        loose(own("cape", Garment::cape, TRUNK, |at, p| {
            p.y < at.chest && p.z < at.back - 0.25 * at.trunk.z
        })),
    ]
}
