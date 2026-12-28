use super::weave::{Fabric, Shine, Weave, grain};
use super::wool::Wool;

impl Wool {
    /// Short wool washed until it felts: low waves in a dense coat.
    pub const BOILED: Self = Self {
        length: 0.018,
        width: 0.00062,
        curl: 3.4,
        stand: 0.5,
        waves: 0.55,
        tuft: 0.0072,
        clump: 0.85,
        lock: 0.0011,
        splay: 0.7,
        stray: [0.04, 0.030],
        fuzz: 0.12,
        under: [0.44, 0.011],
        tint: [0.862, 0.92, 0.962],
        density: 378_500.0,
        clear: 0.06,
        seed: 41,
    };
}

const WEAVE: Weave = Weave {
    name: "boiled",
    pile: Some(Wool::BOILED.pile()),
    wool: Some(Wool::BOILED),
    relief: [0.05, 0.55],
    height,
    gauge: None,
    tiles: 5.0,
    shine: Shine::Soft {
        sheen: 0.05,
        roughness: 0.95,
        rim: 0.55,
    },
    far: true,
};

impl Fabric {
    /// Cloth of [`Wool::BOILED`].
    pub const BOILED: Self = Self::new(&WEAVE);
}

fn height(u: f32, v: f32) -> f32 {
    0.6 * grain(u, v, 18, 16) + 0.4 * grain(u, v, 40, 17)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_relief_tiles() {
        assert!(super::super::weave::tiles(Fabric::BOILED));
    }
}
