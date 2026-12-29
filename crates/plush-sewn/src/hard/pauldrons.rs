use loom_render::Vec3;

use super::made::{Made, Prop, rim};
use crate::count::{float, mirrored};
use crate::doll::Doll;
use crate::form::joints::Link;
use crate::form::weigh::skin;
use crate::needle::goods::Goods;
use crate::needle::kit::{Kit, Spot};
use crate::pattern::Bone;
use crate::stuff::Stuff;

const MADE: Made = Made {
    name: "pauldrons",
    sew: pauldrons,
    flattens: None,
    sits: None,
};

impl Prop {
    /// A pair of layered shoulder plates.
    #[must_use]
    pub const fn pauldrons(stuff: Stuff, trim: Stuff) -> Self {
        Self::of(&MADE, stuff, trim)
    }
}

fn pauldrons(doll: &Doll, goods: &mut Goods, prop: &Prop, size: f32, near: bool) {
    let unit = doll.field.unit;
    let arm = doll.field.frame(Bone::Arm);
    let round = (doll.tape.shape.arm.size.x * 0.5 + 0.045 * unit) * 1.32 * size;
    let root = arm.w_axis.truncate();
    let down = -arm.y_axis.truncate().normalize_or(Vec3::NEG_Y);
    let up = (Vec3::new(0.62, 0.86, -0.05) - down * 0.10).normalize_or(Vec3::Y);
    let (rings, sides) = if near { (4, 16) } else { (2, 7) };
    for right in [false, true] {
        let own = |v: Vec3| if right { v } else { mirrored(v) };
        let bent = |rung| skin([(Link::Shoulder.rung(right, rung), 1.0)]);
        goods.stiff(|goods| {
            for (layer, rung_at) in [(1_u8, 3_usize), (0, 2)] {
                let step_out = f32::from(layer);
                let round = round * (1.0 - 0.10 * step_out);
                let at = root + down * (round * (0.05 + 0.52 * step_out));
                let up = up.lerp(down.with_y(0.0) + Vec3::Y * 0.5, 0.35 * step_out);
                let spot = Spot::on(own(at), own(up), bent(rung_at));
                let ring = |i: usize| {
                    let turn = float(i) / float(rings) * std::f32::consts::FRAC_PI_2 * 1.02;
                    [round * turn.sin(), round * 0.78 * turn.cos()]
                };
                let mut rows: Vec<[f32; 2]> = (0..=rings).map(ring).collect();
                rows.push([round * 0.86, -round * 0.02]);
                let mut kit = Kit {
                    goods: &mut *goods,
                    stuff: prop.stuff,
                    nap: 0.0,
                };
                kit.lathe(&spot, &rows, sides);
                if near {
                    kit.stuff = prop.trim;
                    kit.tube(&rim(&spot, round, 0.010 * unit, 20), 4, true);
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::made::made;
    use super::*;
    use crate::stuff::Fabric;

    #[test]
    fn they_stand_at_the_shoulders() {
        let metal = Fabric::METAL.dyed([0.5; 3]);
        let goods = made(&Prop::pauldrons(metal, metal));
        let mesh = goods.by.values().next();
        let all = mesh.map_or(&[][..], |mesh| &mesh.vertices);
        assert!(!all.is_empty() && all.iter().all(|v| v.at[0].abs() > 0.03));
    }
}
