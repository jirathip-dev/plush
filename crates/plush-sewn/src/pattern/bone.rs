/// A bone a piece is sewn to. A paired one stands for the right side and its mirror.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Bone {
    Hips,
    Head,
    Jaw,
    Tail,
    Ear,
    Arm,
    Fore,
    Leg,
    Shin,
    Foot,
    Wing,
    Tip,
}

impl Bone {
    pub const ALL: [Self; 12] = [
        Self::Hips,
        Self::Head,
        Self::Jaw,
        Self::Tail,
        Self::Ear,
        Self::Arm,
        Self::Fore,
        Self::Leg,
        Self::Shin,
        Self::Foot,
        Self::Wing,
        Self::Tip,
    ];

    #[expect(clippy::as_conversions, reason = "its number is its place in `ALL`")]
    pub(crate) const fn place(self) -> usize {
        self as usize
    }

    /// Whether the bone has a left and a right one.
    #[must_use]
    pub const fn paired(self) -> bool {
        !matches!(self, Self::Hips | Self::Head | Self::Jaw | Self::Tail)
    }

    pub(crate) const fn whole(self) -> Self {
        match self {
            Self::Fore => Self::Arm,
            Self::Shin => Self::Leg,
            Self::Jaw => Self::Head,
            Self::Tip => Self::Wing,
            own => own,
        }
    }
}
