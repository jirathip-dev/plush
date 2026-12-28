use super::weave::{Fabric, Pile, Shine, Weave, grain};

const WEAVE: Weave = Weave {
    name: "shaggy",
    pile: Some(Pile {
        length: 0.046,
        width: 0.0058,
        curl: 0.85,
        lean: 0.55,
        density: 17_000.0,
        wool: 0.0,
        clear: 0.0,
    }),
    wool: None,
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
    /// Long curly fur.
    pub const SHAGGY: Self = Self::new(&WEAVE);
}

fn height(u: f32, v: f32) -> f32 {
    0.6 * grain(u, v, 12, 1) + 0.4 * grain(u, v, 30, 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_relief_tiles() {
        assert!(super::super::weave::tiles(Fabric::SHAGGY));
    }
}
