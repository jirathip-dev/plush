use crate::count::{float, mix};

use super::weave::{Fabric, Pile, Shine, TILE, Weave, grain};

const WEAVE: Weave = Weave {
    name: "knit",
    pile: Some(Pile {
        length: 0.013,
        width: 0.0013,
        curl: 1.0,
        lean: 0.45,
        density: 3_500.0,
        wool: 0.0,
        clear: 0.0,
    }),
    wool: None,
    relief: [0.055, 0.42],
    height,
    gauge: Some(0.036),
    tiles: 4.0,
    shine: Shine::Soft {
        sheen: 0.05,
        roughness: 0.92,
        rim: 0.35,
    },
    far: false,
};

impl Fabric {
    /// Knitted yarn, its rows running round each limb.
    pub const KNIT: Self = Self::new(&WEAVE);
}

fn height(u: f32, v: f32) -> f32 {
    mix(stitch(u, v), grain(u, v, 48, 5), 0.10)
}

fn stitch(u: f32, v: f32) -> f32 {
    let (x, y) = ((u * float(TILE)).fract(), (v * float(TILE)).fract());
    let aside = (x - 0.5).abs() * 2.0;
    [-1.0_f32, 0.0, 1.0].iter().fold(0.0, |high, row| {
        let up = y - row + 0.12;
        if !(0.0..=1.36).contains(&up) {
            return high;
        }
        let off = (aside - (0.16 + 0.52 * up)) / 0.34;
        let round = (1.0 - off * off).max(0.0).sqrt();
        let ends = (up / 1.36 * std::f32::consts::PI).sin().max(0.0).powf(0.45);
        high.max(round * ends)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_relief_tiles() {
        assert!(super::super::weave::tiles(Fabric::KNIT));
    }
}
