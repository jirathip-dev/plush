use std::f32::consts::TAU;

use super::cut::{Cut, Garment, Hung};
use super::ends;
use crate::pattern::Bone::{self, Arm, Foot, Fore, Head, Hips, Leg, Shin};
use crate::stuff::Stuff;

macro_rules! cuts {
    ($($(#[$doc:meta])* pub $own:ident { $($field:ident: $value:expr,)* })*) => {
        impl Garment {$(
            $(#[$doc])*
            #[must_use]
            pub const fn $own(stuff: Stuff) -> Self {
                const CUT: Cut = Cut {
                    name: stringify!($own),
                    $($field: $value,)*
                    ..Cut::PLAIN
                };
                Self::of(&CUT, stuff)
            }
        )*}
    };
}

const SLEEVED: &[Bone] = &[Hips, Arm, Fore, Leg];
const SKIRT: Hung = hung(0.0, 12, false);

const fn hung(from: f32, columns: usize, collar: bool) -> Hung {
    Hung {
        span: [from, TAU - from],
        columns,
        collar,
    }
}

cuts! {
    /// A belt round the waist.
    pub belt {
        lift: 0.056,
        clear: 0.030,
        cell: ends::BELT * 1.2,
        smooth: 0.06,
        on: &[Hips, Leg],
        past: Some(ends::belt),
    }

    /// A pair of boots with soles.
    pub boots {
        lift: 0.026,
        smooth: 0.02,
        on: &[Leg, Shin, Foot],
        usual: [0.52, 0.0, 0.0],
        shape: |fit, p, d| d.max(-0.006 * fit.tape.unit - fit.over_sole(p)),
        past: Some(ends::boots),
        band: Some(|fit, p| fit.over_sole(p) - 0.024 * fit.tape.unit),
    }

    /// A stiff plate from the neck to the waist, with room for the arms.
    pub breastplate {
        lift: 0.034,
        smooth: 0.06,
        stiff: Some(Hips),
        past: Some(ends::breastplate),
    }

    /// A cape from a collar down the back.
    pub cape {
        lift: 0.046,
        on: SLEEVED,
        usual: [0.86, 0.0, 0.30],
        hung: Some(hung(1.75, 7, true)),
        past: Some(ends::cape),
    }

    /// A coat open down the front.
    pub coat {
        lift: 0.038,
        on: SLEEVED,
        usual: [0.66, 0.84, 0.30],
        lined: true,
        hung: Some(hung(0.17, 13, false)),
        past: Some(ends::coat),
    }

    /// A pair of mittens.
    pub gloves {
        lift: 0.017,
        smooth: 0.02,
        on: &[Arm, Fore],
        usual: [0.42, 0.0, 0.0],
        past: Some(ends::gloves),
    }

    /// A stiff open helm to the brows, with room for ears.
    pub helm {
        lift: 0.030,
        smooth: 0.03,
        on: &[Head],
        stiff: Some(Head),
        past: Some(ends::helm),
    }

    /// A hood over the head and shoulders, open round the face, with room for ears.
    pub hood {
        lift: 0.040,
        smooth: 0.085,
        on: &[Head, Hips, Arm],
        lined: true,
        shape: ends::point,
        past: Some(ends::hood),
        keeps: Some(ends::crease),
        rim: Some(0.024),
        mantle: Some(&[Hips, Arm]),
    }

    /// A gown with a long flared skirt.
    pub robe {
        lift: 0.024,
        on: SLEEVED,
        usual: [0.94, 0.86, 0.34],
        hung: Some(SKIRT),
        past: Some(ends::shirt),
    }

    /// A skirt or kilt alone.
    pub skirt {
        lift: 0.024,
        on: &[Hips, Leg],
        usual: [0.42, 0.0, 0.36],
        hung: Some(SKIRT),
    }

    /// Trousers to the ankle.
    pub trousers {
        lift: 0.012,
        on: &[Hips, Leg, Shin],
        usual: [0.94, 0.0, 0.0],
        past: Some(ends::trousers),
    }

    /// A shirt with sleeves and a short skirt below the waist.
    pub tunic {
        lift: 0.021,
        on: SLEEVED,
        usual: [0.42, 0.62, 0.34],
        hung: Some(SKIRT),
        past: Some(ends::shirt),
    }
}

#[cfg(test)]
mod tests;
