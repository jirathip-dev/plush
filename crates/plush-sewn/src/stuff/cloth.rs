use super::weave::{Fabric, Shine, Weave, grain};

const WEAVE: Weave = Weave {
    name: "cloth",
    pile: None,
    wool: None,
    relief: [0.022, 0.74],
    height,
    gauge: None,
    tiles: 5.0,
    shine: Shine::Soft {
        sheen: 0.03,
        roughness: 0.88,
        rim: 0.20,
    },
    far: false,
};

impl Fabric {
    /// Plain woven cotton or linen.
    pub const CLOTH: Self = Self::new(&WEAVE);
}

fn height(u: f32, v: f32) -> f32 {
    weave(u * 16.0, v * 16.0) * 0.8 + 0.2 * grain(u, v, 8, 11)
}

fn weave(x: f32, y: f32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let over = (i + j).rem_euclid(2.0) < 0.5;
    let hump = |t: f32| (t.fract() * std::f32::consts::PI).sin().max(0.0);
    let (own, other) = if over { (x, y) } else { (y, x) };
    hump(own).sqrt() * (0.55 + 0.45 * hump(other))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_relief_tiles() {
        assert!(super::super::weave::tiles(Fabric::CLOTH));
    }
}
