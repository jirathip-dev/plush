use loom_render::{Vec2, Vec3};

use super::reach::Reach;
use crate::stuff::{Fabric, Stuff, dye};

const LEAST: f32 = 1e-4;

fn sized(sizes: &[f32]) -> bool {
    sizes.iter().all(|size| size.is_finite() && *size > LEAST)
}

/// What an eye is made of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EyeKind {
    #[default]
    Bead,
    Button,
    Painted,
}

/// The right eye; the left one mirrors it. Places are on the head bone, seen from the front.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EyeMark {
    pub at: Vec2,
    /// Its full height.
    pub size: f32,
    pub kind: EyeKind,
    pub colour: [f32; 3],
    /// A felt disc sewn on behind it, and how much larger than the eye it is.
    pub backing: Option<(Stuff, f32)>,
    pub lid: Option<[f32; 3]>,
}

/// The right brow: a thin arch of thread.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BrowMark {
    pub at: Vec2,
    pub length: f32,
    pub thick: f32,
    /// How high the middle stands over the ends.
    pub arch: f32,
    /// How far the outer end drops under the inner one.
    pub drop: f32,
    pub colour: [f32; 3],
}

/// A nose standing on the face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoseMark {
    pub at: Vec2,
    pub size: Vec3,
    pub stuff: Stuff,
}

/// A stitched mouth that opens with the face's `open` control.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MouthMark {
    pub at: Vec2,
    pub width: f32,
    /// How far the corners stand over the middle.
    pub smile: f32,
    /// How far it opens at 1.
    pub open: f32,
    /// The thread's thickness.
    pub thread: f32,
    pub colour: [f32; 3],
    pub tongue: [f32; 3],
    /// How far a stitch runs up from the middle, towards the nose.
    pub cleft: f32,
}

/// Soft colour on the right cheek.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlushMark {
    pub at: Vec2,
    pub size: Vec2,
    pub colour: [f32; 3],
}

/// A face as data. Each mark is put where a line from the front meets the baked body, so it fits any head. One with a size of zero, or a number that is not finite, is left out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FaceMarks {
    pub eye: EyeMark,
    pub brow: Option<BrowMark>,
    pub nose: Option<NoseMark>,
    pub mouth: Option<MouthMark>,
    pub blush: Option<BlushMark>,
    /// How far these stitches answer the face's controls.
    pub reach: Reach,
}

impl EyeMark {
    fn sound(self) -> Self {
        let whole = self.at.is_finite() && sized(&[self.size]);
        let (at, size) = if whole {
            (self.at, self.size)
        } else {
            (Vec2::ZERO, 0.0)
        };
        Self {
            at,
            size,
            backing: self.backing.filter(|(_, wide)| sized(&[*wide])),
            ..self
        }
    }
}

impl BrowMark {
    fn sound(&self) -> bool {
        let bent = Vec2::new(self.arch, self.drop);
        self.at.is_finite() && bent.is_finite() && sized(&[self.length, self.thick])
    }
}

impl MouthMark {
    fn sound(&self) -> bool {
        let bent = Vec3::new(self.smile, self.open, self.cleft);
        self.at.is_finite() && bent.is_finite() && sized(&[self.width, self.thread])
    }
}

impl FaceMarks {
    pub(crate) fn sound(self) -> Self {
        Self {
            eye: self.eye.sound(),
            brow: self.brow.filter(BrowMark::sound),
            nose: self
                .nose
                .filter(|nose| nose.at.is_finite() && sized(&nose.size.to_array())),
            mouth: self.mouth.filter(MouthMark::sound),
            blush: self
                .blush
                .filter(|blush| blush.at.is_finite() && sized(&blush.size.to_array())),
            reach: self.reach.sound(),
        }
    }

    /// A plain friendly face for a head of this full size.
    #[must_use]
    pub fn on(head: Vec3) -> Self {
        let dark = dye(0x0024_1916);
        let at = |x: f32, y: f32| Vec2::new(head.x * x, head.y * y);
        Self {
            eye: EyeMark {
                at: at(0.21, 0.05),
                size: head.y * 0.145,
                kind: EyeKind::Bead,
                colour: dye(0x0017_1113),
                backing: None,
                lid: None,
            },
            brow: Some(BrowMark {
                at: at(0.215, 0.215),
                length: head.x * 0.15,
                thick: head.y * 0.017,
                arch: head.y * 0.030,
                drop: head.y * 0.012,
                colour: dark,
            }),
            nose: Some(NoseMark {
                at: at(0.0, -0.045),
                size: head * Vec3::new(0.12, 0.085, 0.08),
                stuff: Fabric::GLOSS.dyed(dark),
            }),
            mouth: Some(MouthMark {
                at: at(0.0, -0.20),
                width: head.x * 0.22,
                smile: head.y * 0.035,
                open: head.y * 0.13,
                thread: head.y * 0.011,
                colour: dark,
                tongue: dye(0x00c8_6a6a),
                cleft: head.y * 0.07,
            }),
            blush: Some(BlushMark {
                at: at(0.34, -0.12),
                size: at(0.20, 0.14),
                colour: dye(0x00e0_7f78),
            }),
            reach: Reach::default(),
        }
    }
}
