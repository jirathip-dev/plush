/// The ground at one point: its height, and its rise along x and along z.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroundPoint {
    pub height: f32,
    pub slope: [f32; 2],
}

impl GroundPoint {
    pub(super) fn plane(&self, here: [f32; 2], there: [f32; 2]) -> f32 {
        let [rise_x, rise_z] = self.slope;
        self.height + rise_x * (there[0] - here[0]) + rise_z * (there[1] - here[1])
    }
}

/// All that plush knows of a world: the ground under one point.
pub trait Ground {
    fn at(&self, x: f32, z: f32) -> GroundPoint;
}

/// A flat floor at one height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Level(pub f32);

impl Ground for Level {
    fn at(&self, _x: f32, _z: f32) -> GroundPoint {
        GroundPoint {
            height: self.0,
            slope: [0.0; 2],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod property_ground;
}
