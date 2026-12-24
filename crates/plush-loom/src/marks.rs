use plushspec::PlushGait;

/// The foot a footfall belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Foot {
    Left,
    Right,
    ForeLeft,
    ForeRight,
    HindLeft,
    HindRight,
}

/// What a host sounds at a mark: a blow or fall landing, a lifted foot touching down, a shot or spell let go.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cue {
    Impact,
    Footfall(Foot),
    Release,
}

/// A cue at a normalized time of its motion, or a fraction of its cycle for a gait.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub cue: Cue,
    pub at: f32,
}

impl Mark {
    pub(crate) const fn new(cue: Cue, at: f32) -> Self {
        Self { cue, at }
    }
}

/// The marks after `from` up to and at `to`; a `to` before `from` is a loop that wrapped, invalid time passes none.
pub fn marks_crossed(marks: &[Mark], from: f32, to: f32) -> impl Iterator<Item = Mark> {
    let valid = from.is_finite() && to.is_finite();
    marks.iter().copied().filter(move |mark| {
        let (after, reached) = (mark.at > from, mark.at <= to);
        valid
            && if to < from {
                after || reached
            } else {
                after && reached
            }
    })
}

/// The biped walk's footfalls as fractions of [`gait_fraction`].
#[must_use]
pub const fn walk_marks() -> [Mark; 2] {
    [
        Mark::new(Cue::Footfall(Foot::Left), 0.25),
        Mark::new(Cue::Footfall(Foot::Right), 0.75),
    ]
}

/// Where path distance `distance` falls in the cycle [`crate::walking_pose`] draws, in [0, 1).
#[must_use]
pub fn gait_fraction(gait: &PlushGait, distance: f32) -> f32 {
    let cycle = 4.0 * gait.stride_length;
    if cycle.is_finite() && cycle > 0.0 && distance.is_finite() {
        distance.rem_euclid(cycle) / cycle
    } else {
        0.0
    }
}
