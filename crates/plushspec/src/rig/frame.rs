use crate::math::{V3, add, dot, scale};

/// A 3×3 matrix stored by rows.
pub type M3 = [[f32; 3]; 3];

const IDENTITY: M3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

pub(crate) fn mat_vec(m: &M3, v: V3) -> V3 {
    m.map(|row| dot(row, v))
}

fn mat_mul(a: &M3, b: &M3) -> M3 {
    let columns = transpose(b);
    let row = |own: V3| {
        [
            dot(own, columns[0]),
            dot(own, columns[1]),
            dot(own, columns[2]),
        ]
    };
    [row(a[0]), row(a[1]), row(a[2])]
}

fn transpose(m: &M3) -> M3 {
    let [x, y, z] = m;
    [[x[0], y[0], z[0]], [x[1], y[1], z[1]], [x[2], y[2], z[2]]]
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
    let [(sx, cx), (sy, cy), (sz, cz)] = [x, y, z].map(|a| (a * DEGREES).sin_cos());
    [
        [cy * cz, -(cy * sz), sy],
        [sx * sy * cz + cx * sz, cx * cz - sx * sy * sz, -(sx * cy)],
        [sx * sz - cx * sy * cz, cx * sy * sz + sx * cz, cx * cy],
    ]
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
    pub(crate) fn moved(&self, v: V3) -> Self {
        Self {
            origin: self.apply(v),
            ..*self
        }
    }

    #[must_use]
    pub(crate) fn turned(&self, m: &M3) -> Self {
        Self {
            rotation: mat_mul(&self.rotation, m),
            ..*self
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
