use std::f32::consts::PI;

use super::weave::{Fabric, Pile, Shine, TILE, Weave, grain};
use super::wool::Wool;
use crate::count::{float, mix};

const PLAIN: Weave = Weave {
    name: "plain",
    pile: None,
    wool: None,
    relief: [0.0, 1.0],
    height: |_, _| 1.0,
    gauge: None,
    tiles: 4.0,
    shine: soft(0.0, 1.0, 0.0),
    far: false,
};

const fn soft(sheen: f32, roughness: f32, rim: f32) -> Shine {
    Shine::Soft {
        sheen,
        roughness,
        rim,
    }
}

const fn hard(roughness: f32, metallic: f32, bump: f32) -> Shine {
    Shine::Hard {
        roughness,
        metallic,
        bump,
    }
}

const fn fur([length, width]: [f32; 2], curl: f32, lean: f32, density: f32) -> Pile {
    Pile {
        length,
        width,
        curl,
        lean,
        density,
        wool: 0.0,
        clear: 0.0,
    }
}

const fn curls(name: &'static str, wool: Wool, height: fn(f32, f32) -> f32) -> Weave {
    Weave {
        name,
        pile: Some(wool.pile()),
        wool: Some(wool),
        height,
        ..SHAG
    }
}

const SHAG: Weave = Weave {
    name: "shaggy",
    pile: Some(fur([0.046, 0.0058], 0.85, 0.55, 17_000.0)),
    relief: [0.05, 0.55],
    height: |u, v| 0.6 * grain(u, v, 12, 1) + 0.4 * grain(u, v, 30, 2),
    tiles: 5.0,
    shine: soft(0.05, 0.95, 0.55),
    far: true,
    ..PLAIN
};

impl Fabric {
    /// Cloth of [`Wool::BOILED`].
    pub const BOILED: Self = Self::new(&curls("boiled", Wool::BOILED, |u, v| {
        0.6 * grain(u, v, 18, 16) + 0.4 * grain(u, v, 40, 17)
    }));

    /// Plain woven cotton or linen.
    pub const CLOTH: Self = Self::new(&Weave {
        name: "cloth",
        relief: [0.022, 0.74],
        height: |u, v| weave(u * 16.0, v * 16.0) * 0.8 + 0.2 * grain(u, v, 8, 11),
        tiles: 5.0,
        shine: soft(0.03, 0.88, 0.20),
        ..PLAIN
    });

    /// Ribs along each limb.
    pub const CORDUROY: Self = Self::new(&Weave {
        name: "corduroy",
        relief: [0.075, 0.45],
        height: |u, v| {
            let rib = (u * float(TILE) * PI).sin().abs().powf(0.6);
            mix(rib, grain(u, v, 50, 10), 0.14)
        },
        gauge: Some(0.030),
        shine: soft(0.1, 0.85, 0.40),
        ..PLAIN
    });

    /// Pressed wool, a little fuzzy.
    pub const FELT: Self = Self::new(&Weave {
        name: "felt",
        pile: Some(fur([0.012, 0.0014], 1.0, 0.55, 5_000.0)),
        relief: [0.03, 0.80],
        height: |u, v| {
            let warp = u + 0.06 * grain(u, v, 6, 6);
            0.4 * grain(u, v, 9, 7) + 0.35 * grain(warp, v, 26, 8) + 0.25 * grain(u, v, 50, 9)
        },
        tiles: 3.0,
        shine: soft(0.04, 0.95, 0.35),
        ..PLAIN
    });

    /// Beads, buttons and other hard shiny things.
    pub const GLOSS: Self = Self::new(&Weave {
        name: "gloss",
        shine: hard(0.16, 0.0, 0.0),
        far: true,
        ..PLAIN
    });

    /// Knitted yarn, its rows running round each limb.
    pub const KNIT: Self = Self::new(&Weave {
        name: "knit",
        pile: Some(fur([0.013, 0.0013], 1.0, 0.45, 3_500.0)),
        relief: [0.055, 0.42],
        height: |u, v| mix(stitch(u, v), grain(u, v, 48, 5), 0.10),
        gauge: Some(0.036),
        shine: soft(0.05, 0.92, 0.35),
        ..PLAIN
    });

    /// Cloth of [`Wool::LAMBSWOOL`].
    pub const LAMBSWOOL: Self = Self::new(&curls("lambswool", Wool::LAMBSWOOL, |u, v| {
        0.6 * grain(u, v, 14, 14) + 0.4 * grain(u, v, 32, 15)
    }));

    /// Creased hide.
    pub const LEATHER: Self = Self::new(&Weave {
        name: "leather",
        relief: [0.028, 0.78],
        height: |u, v| {
            let crease = (grain(u, v, 13, 12) * 2.0 - 1.0).abs().sqrt();
            0.75 * crease + 0.25 * grain(u, v, 34, 13)
        },
        shine: soft(0.02, 0.55, 0.12),
        ..PLAIN
    });

    /// Beaten and polished metal.
    pub const METAL: Self = Self::new(&Weave {
        name: "metal",
        relief: [0.02, 0.92],
        height: |u, v| grain(u, v, 7, 14),
        shine: hard(0.34, 0.75, 0.5),
        far: true,
        ..PLAIN
    });

    /// Long curly fur.
    pub const SHAGGY: Self = Self::new(&SHAG);

    /// Smooth sheet metal, bare or painted, as a wind-up toy is pressed from.
    pub const TIN: Self = Self::new(&Weave {
        name: "tin",
        tiles: 1.0,
        shine: hard(0.36, 0.45, 0.0),
        far: true,
        ..PLAIN
    });

    /// A short dense nap.
    pub const VELVET: Self = Self::new(&Weave {
        name: "velvet",
        pile: Some(fur([0.015, 0.0034], 0.35, 0.72, 26_000.0)),
        relief: [0.012, 0.86],
        height: |u, v| 0.35 * grain(u, v, 5, 3) + 0.65 * grain(u, v, 42, 4),
        shine: soft(0.16, 0.85, 0.60),
        ..PLAIN
    });

    /// The smooth, slightly shiny skin of a moulded doll.
    pub const VINYL: Self = Self::new(&Weave {
        name: "vinyl",
        tiles: 1.0,
        shine: soft(0.045, 0.42, 0.22),
        far: true,
        ..PLAIN
    });
}

fn weave(x: f32, y: f32) -> f32 {
    let [even, level] = [x, y].map(|t| t.rem_euclid(2.0) < 1.0);
    let over = even == level;
    let hump = |t: f32| (t.fract() * PI).sin().max(0.0);
    let (own, other) = if over { (x, y) } else { (y, x) };
    hump(own).sqrt() * (0.55 + 0.45 * hump(other))
}

fn stitch(u: f32, v: f32) -> f32 {
    let (x, y) = ((u * float(TILE)).fract(), (v * float(TILE)).fract());
    let aside = (x - 0.5).abs() * 2.0;
    [1.12_f32, 0.12, -0.88].iter().fold(0.0, |high, row| {
        let up = y + row;
        if !(0.0..=1.36).contains(&up) {
            return high;
        }
        let off = (aside - (0.16 + 0.52 * up)) / 0.34;
        let round = (1.0 - off * off).max(0.0).sqrt();
        let ends = (up / 1.36 * PI).sin().max(0.0).powf(0.45);
        high.max(round * ends)
    })
}

#[cfg(test)]
mod tests;
