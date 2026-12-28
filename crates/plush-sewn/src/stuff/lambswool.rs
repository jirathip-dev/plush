use super::weave::{Fabric, Shine, Weave, grain};
use super::wool::Wool;

impl Wool {
    /// Fine uneven curls that stay apart, over a paler short coat.
    pub const LAMBSWOOL: Self = Self {
        length: 0.030,
        width: 0.00076,
        curl: 4.6,
        stand: 1.1,
        waves: 0.32,
        tuft: 0.0094,
        clump: 0.97,
        lock: 0.00105,
        splay: 0.4,
        stray: [0.042, 0.048],
        fuzz: 0.02,
        under: [0.28, 0.006],
        tint: [0.775, 1.06, 1.28],
        density: 378_500.0,
        clear: 0.06,
        seed: 40,
    };
}

const WEAVE: Weave = Weave {
    name: "lambswool",
    pile: Some(Wool::LAMBSWOOL.pile()),
    wool: Some(Wool::LAMBSWOOL),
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
    /// Cloth of [`Wool::LAMBSWOOL`].
    pub const LAMBSWOOL: Self = Self::new(&WEAVE);
}

fn height(u: f32, v: f32) -> f32 {
    0.6 * grain(u, v, 14, 14) + 0.4 * grain(u, v, 32, 15)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_relief_tiles() {
        assert!(super::super::weave::tiles(Fabric::LAMBSWOOL));
    }
}
