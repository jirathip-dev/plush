use super::weave::{Fabric, Shine, Weave, grain};

const WEAVE: Weave = Weave {
    name: "leather",
    pile: None,
    wool: None,
    relief: [0.028, 0.78],
    height,
    gauge: None,
    tiles: 4.0,
    shine: Shine::Soft {
        sheen: 0.02,
        roughness: 0.55,
        rim: 0.12,
    },
    far: false,
};

impl Fabric {
    /// Creased hide.
    pub const LEATHER: Self = Self::new(&WEAVE);
}

fn height(u: f32, v: f32) -> f32 {
    let crease = (grain(u, v, 13, 12) * 2.0 - 1.0).abs().sqrt();
    0.75 * crease + 0.25 * grain(u, v, 34, 13)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_relief_tiles() {
        assert!(super::super::weave::tiles(Fabric::LEATHER));
    }
}
