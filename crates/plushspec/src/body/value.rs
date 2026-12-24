use super::BodyError;
use super::math::{dot, dot2};

pub(crate) type Lanes = [f32; 3];

/// A value of the body language.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Value {
    F(f32),
    V2([f32; 2]),
    V3([f32; 3]),
    B(bool),
}

impl Value {
    pub(crate) fn components(&self) -> &[f32] {
        match self {
            Self::F(x) => core::slice::from_ref(x),
            Self::V2(v) => v,
            Self::V3(v) => v,
            Self::B(true) => &[1.0],
            Self::B(false) => &[0.0],
        }
    }

    pub(crate) fn width(self) -> usize {
        self.components().len()
    }

    pub(crate) fn from_components(c: &[f32]) -> Result<Self, BodyError> {
        match *c {
            [x] => Ok(Self::F(x)),
            [x, y] => Ok(Self::V2([x, y])),
            [x, y, z] => Ok(Self::V3([x, y, z])),
            _ => Err(BodyError::Type(format!("{} components", c.len()))),
        }
    }

    pub(crate) fn lanes(self) -> Lanes {
        let one = self.width() == 1;
        let at = |i| self.components().get(if one { 0 } else { i }).copied();
        [0, 1, 2].map(|i| at(i).unwrap_or(0.0))
    }
}

pub(crate) fn flag(on: bool) -> Lanes {
    [if on { 1.0 } else { 0.0 }; 3]
}

pub(crate) fn truth(x: Lanes) -> bool {
    x[0] > 0.0
}

pub(crate) fn map(width: usize, x: Lanes, f: impl Fn(f32) -> f32) -> Lanes {
    zip3(width, [x; 3], |v, _, _| f(v))
}

pub(crate) fn zip(width: usize, [x, y]: [Lanes; 2], f: impl Fn(f32, f32) -> f32) -> Lanes {
    zip3(width, [x, y, y], |v, w, _| f(v, w))
}

pub(crate) fn zip3(width: usize, [x, y, z]: [Lanes; 3], f: impl Fn(f32, f32, f32) -> f32) -> Lanes {
    let first = f(x[0], y[0], z[0]);
    match width {
        1 => [first; 3],
        2 => [first, f(x[1], y[1], z[1]), 0.0],
        _ => [first, f(x[1], y[1], z[1]), f(x[2], y[2], z[2])],
    }
}

pub(crate) fn inner(width: usize, x: Lanes, y: Lanes) -> f32 {
    match width {
        1 => x[0] * y[0],
        2 => dot2([x[0], x[1]], [y[0], y[1]]),
        _ => dot(x, y),
    }
}
