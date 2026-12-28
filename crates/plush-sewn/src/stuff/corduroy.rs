use crate::count::{float, mix};

use super::weave::{Fabric, Shine, TILE, Weave, grain};

const WEAVE: Weave = Weave {
    name: "corduroy",
    pile: None,
    wool: None,
    relief: [0.075, 0.45],
    height,
    gauge: Some(0.030),
    tiles: 4.0,
    shine: Shine::Soft {
        sheen: 0.1,
        roughness: 0.85,
        rim: 0.40,
    },
    far: false,
};

impl Fabric {
    /// Ribs along each limb.
    pub const CORDUROY: Self = Self::new(&WEAVE);
}

fn height(u: f32, v: f32) -> f32 {
    let rib = (u * float(TILE) * std::f32::consts::PI)
        .sin()
        .abs()
        .powf(0.6);
    mix(rib, grain(u, v, 50, 10), 0.14)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_relief_tiles() {
        assert!(super::super::weave::tiles(Fabric::CORDUROY));
    }
}
