use super::weave::{Fabric, Shine, Weave};

const WEAVE: Weave = Weave {
    name: "vinyl",
    pile: None,
    wool: None,
    relief: [0.0, 1.0],
    height,
    gauge: None,
    tiles: 1.0,
    shine: Shine::Soft {
        sheen: 0.045,
        roughness: 0.42,
        rim: 0.22,
    },
    far: true,
};

impl Fabric {
    /// The smooth, slightly shiny skin of a moulded doll.
    pub const VINYL: Self = Self::new(&WEAVE);
}

const fn height(_: f32, _: f32) -> f32 {
    1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_smooth_and_has_no_fibres() {
        assert!(!super::super::weave::tiles(Fabric::VINYL) && height(0.3, 0.7) > 0.99);
        assert!(Fabric::VINYL.coat(1.0, true).is_none());
    }
}
