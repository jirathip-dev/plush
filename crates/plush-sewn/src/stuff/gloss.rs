use super::weave::{Fabric, Shine, Weave};

const WEAVE: Weave = Weave {
    name: "gloss",
    pile: None,
    wool: None,
    relief: [0.0, 1.0],
    height,
    gauge: None,
    tiles: 4.0,
    shine: Shine::Hard {
        roughness: 0.16,
        metallic: 0.0,
        bump: 0.0,
    },
    far: true,
};

impl Fabric {
    /// Beads, buttons and other hard shiny things.
    pub const GLOSS: Self = Self::new(&WEAVE);
}

const fn height(_: f32, _: f32) -> f32 {
    1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_relief_tiles() {
        assert!(!super::super::weave::tiles(Fabric::GLOSS) && height(0.3, 0.7) > 0.99);
    }
}
