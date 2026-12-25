use super::made::{Made, Prop, rim};
use crate::count::float;
use crate::doll::Doll;
use crate::needle::goods::Goods;
use crate::needle::kit::{Kit, Spot};
use crate::stuff::Stuff;

const MADE: Made = Made {
    name: "round shield",
    sew: round_shield,
    flattens: None,
    sits: None,
};

impl Prop {
    /// A round shield with a boss, on the left forearm.
    #[must_use]
    pub const fn round_shield(stuff: Stuff, trim: Stuff) -> Self {
        Self::of(&MADE, stuff, trim)
    }
}

fn round_shield(doll: &Doll, goods: &mut Goods, prop: &Prop, size: f32, near: bool) {
    let (stand, own) = super::made::guard(doll);
    let round = 0.235 * size * doll.field.unit;
    let sides = if near { 32 } else { 14 };
    let mut kit = Kit {
        goods,
        stuff: prop.stuff,
        nap: 0.0,
    };
    let spot = stand.spot(own);
    let face = [
        [0.0, 0.20],
        [0.35, 0.18],
        [0.7, 0.10],
        [1.0, 0.0],
        [0.99, -0.05],
    ];
    let back = [[0.99, -0.05], [0.5, 0.08], [0.0, 0.12]];
    kit.lathe(&spot, &face.map(|[r, h]| [r * round, h * round]), sides);
    kit.lathe(&spot, &back.map(|[r, h]| [r * round, h * round]), sides);
    kit.stuff = prop.trim;
    let boss = [
        [0.0, 0.40],
        [0.12, 0.38],
        [0.21, 0.29],
        [0.23, 0.22],
        [0.29, 0.18],
    ];
    kit.lathe(&spot, &boss.map(|[r, h]| [r * round, h * round]), sides / 2);
    let (beads, across) = if near { (40, 6) } else { (14, 3) };
    kit.tube(&rim(&spot, round, 0.055 * round, beads), across, true);
    for i in 0..8_usize {
        let turn = (float(i) + 0.5) / 8.0 * std::f32::consts::TAU;
        let (x, y) = (turn.sin() * 0.8 * round, turn.cos() * 0.8 * round);
        let at = stand.place(x, y, 0.055 * round);
        let stud = [[0.0, 0.05], [0.04, 0.04], [0.055, 0.0]];
        let spot = Spot::on(at, stand.out, own);
        let stud = stud.map(|[r, h]| [r * round, h * round]);
        kit.lathe(&spot, &stud, if near { 8 } else { 4 });
    }
}

#[cfg(test)]
mod tests {
    use super::super::made::made;
    use super::*;
    use crate::stuff::Fabric;

    #[test]
    fn it_is_on_the_left() {
        let metal = Fabric::METAL.dyed([0.5; 3]);
        let goods = made(&Prop::round_shield(metal, metal));
        let mesh = goods.by.values().next();
        let all = mesh.map_or(&[][..], |mesh| &mesh.vertices);
        assert!(!all.is_empty() && all.iter().all(|v| v.at[0] < 0.1));
    }
}
