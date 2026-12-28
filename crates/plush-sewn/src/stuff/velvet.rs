use super::weave::{Fabric, Pile, Shine, Weave, grain};

const WEAVE: Weave = Weave {
    name: "velvet",
    pile: Some(Pile {
        length: 0.015,
        width: 0.0034,
        curl: 0.35,
        lean: 0.72,
        density: 26_000.0,
        wool: 0.0,
        clear: 0.0,
    }),
    wool: None,
    relief: [0.012, 0.86],
    height,
    gauge: None,
    tiles: 4.0,
    shine: Shine::Soft {
        sheen: 0.16,
        roughness: 0.85,
        rim: 0.60,
    },
    far: false,
};

impl Fabric {
    /// A short dense nap.
    pub const VELVET: Self = Self::new(&WEAVE);
}

fn height(u: f32, v: f32) -> f32 {
    0.35 * grain(u, v, 5, 3) + 0.65 * grain(u, v, 42, 4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_relief_tiles() {
        assert!(super::super::weave::tiles(Fabric::VELVET));
    }
}
