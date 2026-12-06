use super::BodyError;

/// A value of the body language.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Value {
    F(f32),
    V2([f32; 2]),
    V3([f32; 3]),
    B(bool),
}

impl Value {
    pub(crate) fn float(self) -> Result<f32, BodyError> {
        match self {
            Self::F(x) => Ok(x),
            other => Err(BodyError::Type(format!("wanted a float, got {other:?}"))),
        }
    }

    pub(crate) fn boolean(self) -> Result<bool, BodyError> {
        match self {
            Self::B(b) => Ok(b),
            other => Err(BodyError::Type(format!("wanted a bool, got {other:?}"))),
        }
    }

    pub(crate) fn vec3(self) -> Result<[f32; 3], BodyError> {
        match self {
            Self::V3(v) => Ok(v),
            other => Err(BodyError::Type(format!("wanted a vec3, got {other:?}"))),
        }
    }

    pub(crate) fn vec2(self) -> Result<[f32; 2], BodyError> {
        match self {
            Self::V2(v) => Ok(v),
            other => Err(BodyError::Type(format!("wanted a vec2, got {other:?}"))),
        }
    }

    pub(crate) fn components(self) -> Vec<f32> {
        match self {
            Self::F(x) => vec![x],
            Self::V2(v) => v.to_vec(),
            Self::V3(v) => v.to_vec(),
            Self::B(b) => vec![if b { 1.0 } else { 0.0 }],
        }
    }

    pub(crate) fn width(self) -> usize {
        match self {
            Self::F(_) | Self::B(_) => 1,
            Self::V2(_) => 2,
            Self::V3(_) => 3,
        }
    }

    pub(crate) fn from_components(c: &[f32]) -> Result<Self, BodyError> {
        match *c {
            [x] => Ok(Self::F(x)),
            [x, y] => Ok(Self::V2([x, y])),
            [x, y, z] => Ok(Self::V3([x, y, z])),
            _ => Err(BodyError::Type(format!("{} components", c.len()))),
        }
    }

    pub(crate) fn map(self, f: impl Fn(f32) -> f32) -> Result<Self, BodyError> {
        Self::from_components(&self.components().into_iter().map(f).collect::<Vec<_>>())
    }

    pub(crate) fn zip(self, other: Self, f: impl Fn(f32, f32) -> f32) -> Result<Self, BodyError> {
        let (a, b) = (self.components(), other.components());
        let n = a.len().max(b.len());
        let pick = |v: &Vec<f32>, i: usize| -> Result<f32, BodyError> {
            if v.len() == 1 {
                v.first()
                    .copied()
                    .ok_or_else(|| BodyError::Type("empty".into()))
            } else {
                v.get(i)
                    .copied()
                    .ok_or_else(|| BodyError::Type("widths differ".into()))
            }
        };
        let out = (0..n)
            .map(|i| Ok(f(pick(&a, i)?, pick(&b, i)?)))
            .collect::<Result<Vec<_>, BodyError>>()?;
        Self::from_components(&out)
    }

    pub(crate) fn zip3(
        self,
        b: Self,
        c: Self,
        f: impl Fn(f32, f32, f32) -> f32,
    ) -> Result<Self, BodyError> {
        let n = self.width().max(b.width()).max(c.width());
        let vals = [self.components(), b.components(), c.components()];
        let pick = |v: &Vec<f32>, i: usize| -> f32 {
            if v.len() == 1 {
                v.first().copied().unwrap_or(0.0)
            } else {
                v.get(i).copied().unwrap_or(0.0)
            }
        };
        let [va, vb, vc] = &vals;
        let out: Vec<f32> = (0..n)
            .map(|i| f(pick(va, i), pick(vb, i), pick(vc, i)))
            .collect();
        Self::from_components(&out)
    }
}
