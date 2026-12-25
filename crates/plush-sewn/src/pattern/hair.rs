use loom_render::Vec3;

use super::Pattern;
use super::bone::Bone;
use super::piece::Piece;
use crate::stuff::Stuff;

/// Moulded hair: one smooth shell over the head, combed from the crown, with locks blended into it. Shares are of the head's own size.
#[derive(Clone, Debug, PartialEq)]
pub struct Hair {
    pub stuff: Stuff,
    /// How far the shell stands off the head.
    pub thick: f32,
    /// How high over the middle of the head the hairline runs over the brow.
    pub line: f32,
    /// Where the fringe parts, from -1 at the left temple to 1 at the right, and how far the hairline rises there.
    pub part: [f32; 2],
    /// How far under the middle of the head it ends before the ears, and at the back.
    pub sides: f32,
    pub nape: f32,
    /// How deep the comb's grooves are.
    pub comb: f32,
    /// Buns, tails and tufts on the head, in metres, each flat, paired or hollow as any piece; `bone`, `loose` and `stuff` are not read.
    pub locks: Vec<Piece>,
}

impl Hair {
    /// Short all round, swept from a side parting.
    #[must_use]
    pub const fn short(stuff: Stuff) -> Self {
        Self {
            stuff,
            thick: 0.055,
            line: 0.215,
            part: [0.45, 0.10],
            sides: 0.02,
            nape: 0.22,
            comb: 0.011,
            locks: Vec::new(),
        }
    }

    /// Straight to the jaw, with a full fringe.
    #[must_use]
    pub fn bob(stuff: Stuff) -> Self {
        Self {
            thick: 0.075,
            line: 0.16,
            part: [0.0, 0.0],
            sides: 0.34,
            nape: 0.44,
            ..Self::short(stuff)
        }
    }

    /// Pulled back from the brow, for a bun or a tail.
    #[must_use]
    pub fn swept(stuff: Stuff) -> Self {
        Self {
            thick: 0.045,
            line: 0.27,
            part: [0.3, 0.07],
            sides: 0.05,
            nape: 0.28,
            ..Self::short(stuff)
        }
    }

    /// The same hair with more locks.
    #[must_use]
    pub fn with(mut self, locks: impl IntoIterator<Item = Piece>) -> Self {
        self.locks.extend(locks);
        self
    }

    /// A bun of this size on the back of a head.
    #[must_use]
    pub fn bun(self, head: Vec3, size: f32) -> Self {
        let at = Vec3::new(0.0, head.y * 0.30, -head.z * 0.53);
        let bun = Piece::ball(Bone::Head, at, Vec3::new(1.0, 0.92, 0.88) * size);
        self.with([bun.blend(size * 0.10)])
    }

    /// A tail this long, tied at the back of a head.
    #[must_use]
    pub fn tail(self, head: Vec3, long: f32) -> Self {
        let root = Vec3::new(0.0, head.y * 0.20, -head.z * 0.50);
        let knee = root + Vec3::new(0.0, long * 0.05, -long * 0.38);
        let round = long * 0.19;
        let tie = Piece::bar(Bone::Head, root, knee - root, [round * 0.55, round]);
        let fall = Vec3::new(0.0, -long * 0.72, -long * 0.10);
        let end = Piece::bar(Bone::Head, knee, fall, [round, round * 0.42]);
        self.with([tie.blend(round * 0.4), end.blend(round * 0.8)])
    }
}

impl Pattern {
    /// Puts moulded hair on the head.
    #[must_use]
    pub fn haired(mut self, hair: Hair) -> Self {
        self.hair = Some(hair);
        self
    }
}
