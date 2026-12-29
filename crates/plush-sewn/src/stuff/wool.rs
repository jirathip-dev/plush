use super::weave::Pile;

const LIVE: f32 = 0.065;
const THICKER: f32 = 6.0;
const LONGEST: f32 = 10.0;
const FINEST: f32 = 1e-9;
const MOST: f32 = 100.0;
const DENSEST: f32 = 1e12;

const fn held(value: f32, most: f32) -> f32 {
    if value.is_nan() {
        0.0
    } else {
        value.clamp(0.0, most)
    }
}

const fn or(value: f32, other: f32) -> f32 {
    if value.is_finite() { value } else { other }
}

const fn kind(share: f32, length: f32) -> [f32; 2] {
    let length = held(length, LONGEST);
    let grows = length > FINEST;
    [if grows { held(share, 1.0) } else { 0.0 }, length]
}

/// One wool as a recipe, in metres on a toy about a metre and a half tall. The live coat and a film's fibres both come from it, with every number put in its range first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wool {
    /// A lock's length from root to tip.
    pub length: f32,
    pub width: f32,
    /// How far a lock turns from root to tip, in radians.
    pub curl: f32,
    /// How steeply locks stand off the skin, 0 flat to about 1.
    pub stand: f32,
    /// The share of locks that wave and do not curl.
    pub waves: f32,
    /// Metres across one tuft of skin, whose fibres make one lock.
    pub tuft: f32,
    /// How far a tuft's fibres gather into its lock, 0 to 1.
    pub clump: f32,
    /// How thick a lock is, from its middle out.
    pub lock: f32,
    /// How far a lock opens at its tip.
    pub splay: f32,
    /// The share of fibres that stray alone over the locks, and their length. Without length they are locks too.
    pub stray: [f32; 2],
    /// The share of fibres that stand loose among the locks.
    pub fuzz: f32,
    /// The share of fibres in the short coat under the locks, and their length. Without length they are locks too.
    pub under: [f32; 2],
    /// How the short coat's colour differs from the dye, a share for each part of the light.
    pub tint: [f32; 3],
    /// Fibres a square metre in a film.
    pub density: f32,
    /// Metres that a fibre keeps off a hard part sewn on the skin, or three quarters of its root's own distance if that is less.
    pub clear: f32,
    pub seed: u32,
}

impl Wool {
    /// Short wool washed until it felts: low waves in a dense coat.
    pub const BOILED: Self = Self {
        length: 0.018,
        width: 0.00062,
        curl: 3.4,
        stand: 0.5,
        waves: 0.55,
        tuft: 0.0072,
        clump: 0.85,
        lock: 0.0011,
        splay: 0.7,
        stray: [0.04, 0.030],
        fuzz: 0.12,
        under: [0.44, 0.011],
        tint: [0.862, 0.92, 0.962],
        density: 378_500.0,
        clear: 0.06,
        seed: 41,
    };

    /// Fine uneven curls that stay apart, over a paler short coat.
    pub const LAMBSWOOL: Self = Self {
        length: 0.030,
        width: 0.00076,
        curl: 4.6,
        stand: 1.1,
        waves: 0.32,
        tuft: 0.0094,
        clump: 0.97,
        lock: 0.00105,
        splay: 0.4,
        stray: [0.042, 0.048],
        fuzz: 0.02,
        under: [0.28, 0.006],
        tint: [0.775, 1.06, 1.28],
        density: 378_500.0,
        clear: 0.06,
        seed: 40,
    };

    /// The live coat of this wool: fewer and thicker fibres in the same tufts.
    #[must_use]
    pub const fn pile(&self) -> Pile {
        let own = self.cleaned();
        Pile {
            length: own.length,
            width: own.width * THICKER,
            curl: (own.curl / 5.0).min(1.0),
            lean: (0.95 - 0.4 * own.stand).max(0.3),
            density: own.density * LIVE,
            wool: own.tuft,
            clear: own.clear,
        }
    }

    const fn cleaned(&self) -> Self {
        let [strays, stray] = self.stray;
        let [felted, short] = self.under;
        let [red, green, blue] = self.tint;
        Self {
            length: held(self.length, LONGEST),
            width: held(self.width, LONGEST),
            curl: held(self.curl, MOST),
            stand: held(self.stand, MOST),
            waves: held(self.waves, 1.0),
            tuft: held(self.tuft, LONGEST),
            clump: held(self.clump, 1.0),
            lock: held(self.lock, LONGEST),
            splay: held(self.splay, MOST),
            stray: kind(strays, stray),
            fuzz: held(self.fuzz, 1.0),
            under: kind(felted, short),
            tint: [
                held(or(red, 1.0), MOST),
                held(or(green, 1.0), MOST),
                held(or(blue, 1.0), MOST),
            ],
            density: held(or(self.density, 0.0), DENSEST),
            clear: held(self.clear, LONGEST),
            seed: self.seed,
        }
    }

    pub(crate) fn sized(&self, unit: f32) -> Option<Self> {
        let own = self.cleaned();
        let [strays, stray] = own.stray;
        let [felted, short] = own.under;
        let own = Self {
            length: own.length * unit,
            width: own.width * unit,
            tuft: own.tuft * unit,
            lock: own.lock * unit,
            stray: [strays, stray * unit],
            under: [felted, short * unit],
            density: own.density / (unit * unit),
            clear: own.clear * unit,
            ..own
        };
        let grows = unit.is_finite() && own.length > FINEST && own.width > FINEST;
        grows.then_some(own)
    }
}

#[cfg(test)]
mod tests;
