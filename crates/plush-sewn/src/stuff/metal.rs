use super::weave::{Fabric, Shine, Weave, grain};

const WEAVE: Weave = Weave {
    name: "metal",
    pile: None,
    wool: None,
    relief: [0.02, 0.92],
    height,
    gauge: None,
    tiles: 4.0,
    shine: Shine::Hard {
        roughness: 0.34,
        metallic: 0.75,
        bump: 0.5,
    },
    far: true,
};

impl Fabric {
    /// Beaten and polished metal.
    pub const METAL: Self = Self::new(&WEAVE);
}

fn height(u: f32, v: f32) -> f32 {
    grain(u, v, 7, 14)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_relief_tiles() {
        assert!(super::super::weave::tiles(Fabric::METAL));
    }
}
