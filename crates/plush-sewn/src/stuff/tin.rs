use super::weave::{Fabric, Shine, Weave};

const WEAVE: Weave = Weave {
    name: "tin",
    pile: None,
    wool: None,
    relief: [0.0, 1.0],
    height,
    gauge: None,
    tiles: 1.0,
    shine: Shine::Hard {
        roughness: 0.36,
        metallic: 0.45,
        bump: 0.0,
    },
    far: true,
};

impl Fabric {
    /// Smooth sheet metal, bare or painted, as a wind-up toy is pressed from.
    pub const TIN: Self = Self::new(&WEAVE);
}

const fn height(_: f32, _: f32) -> f32 {
    1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_smooth_and_has_no_fibres() {
        assert!(!super::super::weave::tiles(Fabric::TIN) && height(0.3, 0.7) > 0.99);
        assert!(Fabric::TIN.coat(1.0, true).is_none());
    }
}
