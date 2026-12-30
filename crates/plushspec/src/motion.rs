use crate::error::{MOTION_SCHEMA_VERSION, PlushSpecError, check_schema_version};
use file::Object;
use std::collections::BTreeSet;

pub use grid::SoftField;

mod file;
mod grid;
mod number;

const UNIT: f32 = 1e-3;

/// What a simulation made of one soft thing, saved frame by frame (BODY.md §3). All of it is told of the thing at rest, before any pose. It and its parts are JSON alone, and `serde` refuses in them what [`SoftMotion::from_json_str`] and [`SoftMotion::to_json`] refuse.
#[derive(Debug, Clone, PartialEq)]
pub struct SoftMotion {
    pub schema_version: u32,
    pub id: String,
    /// Seconds from one frame to the next.
    pub seconds: f32,
    /// Metres from one place of the grid to the next.
    pub grain: f32,
    pub frames: Vec<SoftFrame>,
}

/// One moment. It is whole by itself: no frame needs another.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SoftFrame {
    /// The places of the grid that are not where the pose alone has them.
    pub moved: Vec<SoftPlace>,
    pub late: SoftLate,
    /// Where fibres are pressed or wet. Any skin with fibres can take them, also one that never moves.
    pub marks: Vec<SoftMark>,
}

/// A place of the grid, `on` times the grain from the origin, and how far it has moved.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SoftPlace {
    pub on: [i32; 3],
    pub by: [f32; 3],
}

/// How much further than the pose the loose parts are turned about their joints, each a unit quaternion `[x, y, z, w]` in its joint's own axes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SoftLate {
    pub ear_l: [f32; 4],
    pub ear_r: [f32; 4],
    pub tail: [f32; 4],
}

/// A ball in which fibres are pressed flat, wet or both, each from 0 to 1: all of it to half its radius, then less, to none at its edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SoftMark {
    pub at: [f32; 3],
    pub radius: f32,
    pub pressed: f32,
    pub wet: f32,
}

const STILL: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

impl Default for SoftLate {
    fn default() -> Self {
        Self {
            ear_l: STILL,
            ear_r: STILL,
            tail: STILL,
        }
    }
}

impl SoftLate {
    #[must_use]
    pub fn is_still(&self) -> bool {
        *self == Self::default()
    }

    fn sound(&self) -> Result<(), &'static str> {
        let long = |turn: [f32; 4]| turn.iter().map(|x| x * x).sum::<f32>();
        let one = |turn| (1.0 - UNIT..=1.0 + UNIT).contains(&long(turn));
        let kept = [self.ear_l, self.ear_r, self.tail].into_iter().all(one);
        kept.then_some(())
            .ok_or("late: a turn that is not one long")
    }
}

impl SoftFrame {
    /// Whether the thing is just as its pose has it, with no mark on it.
    #[must_use]
    pub fn is_still(&self) -> bool {
        *self == Self::default()
    }

    fn sound(&self) -> Result<(), &'static str> {
        let places: BTreeSet<_> = self.moved.iter().map(|own| own.on).collect();
        if places.len() != self.moved.len() {
            return Err("moved: one place twice");
        }
        self.moved.iter().try_for_each(SoftPlace::sound)?;
        self.late.sound()?;
        self.marks.iter().try_for_each(SoftMark::sound)
    }
}

fn finite(all: &[f32]) -> bool {
    all.iter().all(|x| x.is_finite())
}

impl SoftPlace {
    fn sound(&self) -> Result<(), &'static str> {
        let kept = finite(&self.by);
        kept.then_some(()).ok_or("moved: not a finite number")
    }
}

impl SoftMark {
    fn sound(&self) -> Result<(), &'static str> {
        let share = |x: f32| (0.0..=1.0).contains(&x);
        let radius = self.radius.is_finite() && self.radius >= 0.0;
        let kept = finite(&self.at) && radius && share(self.pressed) && share(self.wet);
        kept.then_some(()).ok_or("marks: a number out of its range")
    }
}

impl SoftMotion {
    /// A motion with no frame yet. `seconds` and `grain` are finite and over 0, or it is refused as a file with them is.
    pub fn new(id: impl Into<String>, seconds: f32, grain: f32) -> Result<Self, PlushSpecError> {
        let own = Self {
            schema_version: MOTION_SCHEMA_VERSION,
            id: id.into(),
            seconds,
            grain,
            frames: Vec::new(),
        };
        own.sound()?;
        Ok(own)
    }

    /// Reads a motion file: version 1 only, its own keys alone, every number in its range.
    pub fn from_json_str(json: &str) -> Result<Self, PlushSpecError> {
        check_schema_version(json, MOTION_SCHEMA_VERSION)?;
        let Object(own): Object<Self> = serde_json::from_str(json)?;
        own.sound()?;
        Ok(own)
    }

    fn sound(&self) -> Result<(), PlushSpecError> {
        if self.schema_version != MOTION_SCHEMA_VERSION {
            let own = self.schema_version;
            return Err(PlushSpecError::UnsupportedSchemaVersion(own));
        }
        let wrong = |at: String| PlushSpecError::MotionNotSound { at };
        let sized = |x: f32| x.is_finite() && x > 0.0;
        if !sized(self.seconds) || !sized(self.grain) {
            return Err(wrong("seconds and grain must be over 0".into()));
        }
        for (i, frame) in self.frames.iter().enumerate() {
            let told = frame.sound();
            told.map_err(|why| wrong(format!("frame {i}, {why}")))?;
        }
        Ok(())
    }

    /// The motion as a file, which reads back as the same numbers. What a file may not hold is refused here as it is in reading.
    pub fn to_json(&self) -> Result<String, PlushSpecError> {
        self.sound()?;
        Ok(serde_json::to_string(&Object(self))?)
    }
}

#[cfg(test)]
mod tests;
