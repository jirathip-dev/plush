use super::weave::{Fabric, Pile, Shine, Weave, grain};

const WEAVE: Weave = Weave {
    name: "felt",
    pile: Some(Pile {
        length: 0.012,
        width: 0.0014,
        curl: 1.0,
        lean: 0.55,
        density: 5_000.0,
        wool: 0.0,
        clear: 0.0,
    }),
    wool: None,
    relief: [0.03, 0.80],
    height,
    gauge: None,
    tiles: 3.0,
    shine: Shine::Soft {
        sheen: 0.04,
        roughness: 0.95,
        rim: 0.35,
    },
    far: false,
};

impl Fabric {
    /// Pressed wool, a little fuzzy.
    pub const FELT: Self = Self::new(&WEAVE);
}

fn height(u: f32, v: f32) -> f32 {
    let warp = u + 0.06 * grain(u, v, 6, 6);
    0.4 * grain(u, v, 9, 7) + 0.35 * grain(warp, v, 26, 8) + 0.25 * grain(u, v, 50, 9)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_relief_tiles() {
        assert!(super::super::weave::tiles(Fabric::FELT));
    }
}
