use std::cmp::Ordering;

use loom_procgen::{Pixels, height_normal_map};
use loom_render::Coat;

use crate::count::{chance, float, mix, whole};

const SIZE: u32 = 128;
pub(crate) const TILE: usize = 4;

/// The fibres that stand on a fabric, for a toy about a metre and a half tall; `density` is roots a square metre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pile {
    pub length: f32,
    pub width: f32,
    pub curl: f32,
    pub lean: f32,
    pub density: f32,
}

/// How a fabric takes light.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shine {
    Soft {
        sheen: f32,
        roughness: f32,
        rim: f32,
    },
    Hard {
        roughness: f32,
        metallic: f32,
        bump: f32,
    },
}

/// All there is to one fabric. A host may define its own beside the ones here.
#[derive(Clone, Copy, Debug)]
pub struct Weave {
    /// Tells it from every other fabric.
    pub name: &'static str,
    pub pile: Option<Pile>,
    /// How strong its relief is, and how dark its deepest points lie.
    pub relief: [f32; 2],
    /// The relief's height at a place in one tile, 0 to 1. It must meet itself at the tile's edges.
    pub height: fn(f32, f32) -> f32,
    /// The width of one stitch or rib, for a fabric that runs round each limb; others lie evenly all over.
    pub gauge: Option<f32>,
    /// How many tiles of relief a metre holds, for a fabric without a gauge.
    pub tiles: f32,
    pub shine: Shine,
    /// Whether it still looks different from felt far away.
    pub far: bool,
}

/// What a surface is made of. Each kind is an associated constant in its own file: `Fabric::FELT`, `Fabric::KNIT`.
#[derive(Clone, Copy, Debug)]
pub struct Fabric(&'static Weave);

impl Default for Fabric {
    fn default() -> Self {
        Self::FELT
    }
}

impl PartialEq for Fabric {
    fn eq(&self, other: &Self) -> bool {
        self.0.name == other.0.name
    }
}

impl Eq for Fabric {}

impl PartialOrd for Fabric {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Fabric {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.name.cmp(other.0.name)
    }
}

impl Fabric {
    #[must_use]
    pub const fn new(weave: &'static Weave) -> Self {
        Self(weave)
    }

    #[must_use]
    pub const fn weave(self) -> &'static Weave {
        self.0
    }

    /// Cloth of this kind in a linear colour.
    #[must_use]
    pub const fn dyed(self, colour: [f32; 3]) -> Stuff {
        Stuff {
            fabric: self,
            colour,
        }
    }

    pub(crate) fn coat(self, unit: f32, near: bool) -> Option<Coat> {
        let pile = self.0.pile.filter(|_| near || self.0.far)?;
        let (thick, few) = if near { (1.0, 1.0) } else { (2.0, 0.22) };
        Some(Coat {
            length: pile.length * unit,
            width: pile.width * unit * thick,
            curl: pile.curl,
            lean: pile.lean,
            density: pile.density * few / (unit * unit),
            seed: 7,
        })
    }

    /// Its tileable relief: a normal and how deep it lies.
    #[must_use]
    pub fn relief(self) -> Pixels {
        let [strong, floor] = self.0.relief;
        height_normal_map(SIZE, strong, floor, self.0.height)
    }
}

/// A fabric in a linear colour.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stuff {
    pub fabric: Fabric,
    pub colour: [f32; 3],
}

/// The linear colour of a `0xRRGGBB` screen colour.
#[must_use]
pub fn dye(rgb: u32) -> [f32; 3] {
    let [_, r, g, b] = rgb.to_be_bytes();
    [r, g, b].map(|c| (f32::from(c) / 255.0).powf(2.2))
}

pub(super) fn grain(u: f32, v: f32, cells: usize, salt: i32) -> f32 {
    let split = |x: f32| {
        let on = x.rem_euclid(1.0) * float(cells);
        let low = whole(on, cells - 1);
        let t = (on - float(low)).clamp(0.0, 1.0);
        (low, t * t * (3.0 - 2.0 * t))
    };
    let [(x, across), (y, down)] = [u, v].map(split);
    let at = |i: usize, j: usize| {
        let own = |n: usize| i32::try_from(n % cells).unwrap_or(0);
        chance(own(x + i), own(y + j), salt)
    };
    mix(
        mix(at(0, 0), at(1, 0), across),
        mix(at(0, 1), at(1, 1), across),
        down,
    )
}

#[cfg(test)]
pub(super) fn tiles(fabric: Fabric) -> bool {
    let height = fabric.weave().height;
    let near = |a: f32, b: f32| (a - b).abs() < 0.02;
    let along = || (0..64_usize).map(|i| float(i) / 64.0);
    let seamless = along()
        .all(|t| near(height(t, 0.0), height(t, 1.0)) && near(height(0.0, t), height(1.0, t)));
    let all = || along().flat_map(|u| along().map(move |v| height(u, v)));
    seamless && all().all(|h| (0.0..=1.0).contains(&h)) && !near(all().fold(1.0, f32::min), 1.0)
}
