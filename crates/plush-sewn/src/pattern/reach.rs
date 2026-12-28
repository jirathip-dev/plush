use crate::count::finite;
use plush_loom::{Control, Face, Gaze, Look, Sides};

const MOST: f32 = 2.0;

/// How far a toy's own stitches answer each face control. 1 shows a set face as it is drawn, a shy toy has less, a bright one more, and 0 does not answer at all.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reach {
    pub gaze: f32,
    pub blink: f32,
    /// How the eyes are held: `wide` and `squint`.
    pub lids: f32,
    /// `raise` and `knit`.
    pub brows: f32,
    /// The mouth, or a beak.
    pub open: f32,
    pub smile: f32,
}

impl Default for Reach {
    fn default() -> Self {
        Self::of(1.0)
    }
}

impl Reach {
    /// All of a face at `amount`, but blinks, which always shut the eyes.
    #[must_use]
    pub const fn of(amount: f32) -> Self {
        Self {
            gaze: amount,
            blink: 1.0,
            lids: amount,
            brows: amount,
            open: amount,
            smile: amount,
        }
    }

    pub(super) fn sound(self) -> Self {
        let within = |own: f32| finite(own, 1.0).clamp(0.0, MOST);
        Self {
            gaze: within(self.gaze),
            blink: within(self.blink),
            lids: within(self.lids),
            brows: within(self.brows),
            open: within(self.open),
            smile: within(self.smile),
        }
    }

    pub(crate) const fn to(&self, control: Control) -> f32 {
        match control {
            Control::Gaze => self.gaze,
            Control::Blink => self.blink,
            Control::Wide | Control::Squint => self.lids,
            Control::Raise | Control::Knit => self.brows,
            Control::Open => self.open,
            Control::Smile => self.smile,
        }
    }

    pub(crate) fn answer(&self, look: &Look) -> Face {
        let face = look.face;
        let own = |sides: Sides, by: f32, low: f32| {
            sides.map(|value| (finite(value, 0.0) * by).clamp(low, 1.0))
        };
        let idle = finite(look.idle.blink, 0.0).clamp(0.0, 1.0);
        let shut = own(face.blink, 1.0, 0.0).map(|own| 1.0 - (1.0 - own) * (1.0 - idle));
        Face {
            gaze: Gaze {
                at: face.gaze.at,
                pull: finite(face.gaze.pull, 0.0).clamp(0.0, 1.0) * self.gaze,
            },
            blink: own(shut, self.blink, 0.0),
            wide: own(face.wide, self.lids, -1.0),
            squint: own(face.squint, self.lids, 0.0),
            raise: own(face.raise, self.brows, -1.0),
            knit: own(face.knit, self.brows, -1.0),
            open: (finite(face.open, 0.0) * self.open).clamp(0.0, 1.3),
            smile: own(face.smile, self.smile, -1.0),
        }
    }
}
