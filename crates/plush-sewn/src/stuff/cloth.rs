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
    let [even, level] = [x, y].map(|t| t.rem_euclid(2.0) < 1.0);
    let over = even == level;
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

    #[test]
    fn threads_go_over_and_under_in_turn() {
        let near = |x, y, wanted: f32| (weave(x, y) - wanted).abs() < 1e-3;
        assert!(near(0.5, 0.5, 1.0) && near(1.5, 0.5, 1.0));
        assert!(near(0.5, 0.0, 0.55) && near(0.5, 1.0, 0.0));
        assert!(near(1.0, 0.5, 0.55) && near(0.0, 0.5, 0.0));
        assert!(near(-1e-9, 0.5, 0.55) && near(0.5, -1e-9, 0.0));
    }
}
