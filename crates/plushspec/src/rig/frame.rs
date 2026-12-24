use crate::body::math::{V3, add, scale};

/// A 3×3 matrix stored by rows.
pub type M3 = [[f32; 3]; 3];

const IDENTITY: M3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

pub(crate) fn mat_vec(m: &M3, v: V3) -> V3 {
    m.map(|row| row[0] * v[0] + row[1] * v[1] + row[2] * v[2])
}

fn mat_mul(a: &M3, b: &M3) -> M3 {
    a.map(|row| {
        [0, 1, 2].map(|j| {
            let col = b.map(|r| r.get(j).copied().unwrap_or(0.0));
            row[0] * col[0] + row[1] * col[1] + row[2] * col[2]
        })
    })
}

fn transpose(m: &M3) -> M3 {
    [0, 1, 2].map(|j| m.map(|row| row.get(j).copied().unwrap_or(0.0)))
}

#[must_use]
pub fn rx(a: f32) -> M3 {
    [
        [1.0, 0.0, 0.0],
        [0.0, a.cos(), -a.sin()],
        [0.0, a.sin(), a.cos()],
    ]
}

#[must_use]
pub fn ry(a: f32) -> M3 {
    [
        [a.cos(), 0.0, a.sin()],
        [0.0, 1.0, 0.0],
        [-a.sin(), 0.0, a.cos()],
    ]
}

#[must_use]
pub fn rz(a: f32) -> M3 {
    [
        [a.cos(), -a.sin(), 0.0],
        [a.sin(), a.cos(), 0.0],
        [0.0, 0.0, 1.0],
    ]
}

pub(crate) const DEGREES: f32 = std::f32::consts::PI / 180.0;

/// `rx(x) · ry(y) · rz(z)`, angles in degrees.
#[must_use]
pub fn euler(x: f32, y: f32, z: f32) -> M3 {
    mat_mul(
        &mat_mul(&rx(x * DEGREES), &ry(y * DEGREES)),
        &rz(z * DEGREES),
    )
}

/// A rigid frame with uniform scale: `apply(p) = s · (rotation · p) + origin`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub rotation: M3,
    pub origin: V3,
    pub s: f32,
}

impl Default for Frame {
    fn default() -> Self {
        Self {
            rotation: IDENTITY,
            origin: [0.0; 3],
            s: 1.0,
        }
    }
}

impl Frame {
    #[must_use]
    pub fn t(v: V3) -> Self {
        Self {
            origin: v,
            ..Self::default()
        }
    }

    #[must_use]
    pub fn r(m: M3) -> Self {
        Self {
            rotation: m,
            ..Self::default()
        }
    }

    #[must_use]
    pub fn then(&self, b: &Self) -> Self {
        Self {
            rotation: mat_mul(&self.rotation, &b.rotation),
            origin: add(
                scale(mat_vec(&self.rotation, b.origin), self.s),
                self.origin,
            ),
            s: self.s * b.s,
        }
    }

    #[must_use]
    pub fn apply(&self, p: V3) -> V3 {
        add(scale(mat_vec(&self.rotation, p), self.s), self.origin)
    }

    /// `inverse(self) · p`: the point in this frame's own space.
    #[must_use]
    pub fn local(&self, p: V3) -> V3 {
        let (rows, offset) = self.inverse();
        add(mat_vec(&rows, p), offset)
    }

    pub(crate) fn inverse(&self) -> (M3, V3) {
        let inv = 1.0 / self.s;
        let rows = transpose(&self.rotation).map(|row| row.map(|c| inv * c));
        let offset = scale(mat_vec(&rows, self.origin), -1.0);
        (rows, offset)
    }
}
