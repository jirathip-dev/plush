use plushspec::{PlushRigPose, blend};

/// Smoothly blends between rig poses across activity transitions without snapping.
#[derive(Clone, Debug, PartialEq)]
pub struct PoseBlender {
    current: PlushRigPose,
    rate: f32,
}

impl PoseBlender {
    /// Creates a blender starting at `initial` with exponential smoothing `rate` (1/s).
    #[must_use]
    pub fn new(initial: PlushRigPose, rate: f32) -> Self {
        Self {
            current: initial,
            rate: if rate.is_finite() && rate > 0.0 {
                rate
            } else {
                8.0
            },
        }
    }

    /// Advances the blended pose toward `target` over `dt` seconds.
    pub fn step(&mut self, target: &PlushRigPose, dt: f32) -> &PlushRigPose {
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        let alpha = (1.0 - (-self.rate * dt).exp()).clamp(0.0, 1.0);
        self.current = blend(&self.current, target, alpha);
        self.current.eyes.clone_from(&target.eyes);
        self.current.mouth = target.mouth;
        self.current.tongue = target.tongue;
        &self.current
    }

    /// Current blended pose.
    #[must_use]
    pub const fn pose(&self) -> &PlushRigPose {
        &self.current
    }
}

#[cfg(test)]
mod tests {
    #[cfg(not(target_family = "wasm"))]
    mod property_blend;
}
