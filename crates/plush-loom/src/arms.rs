use plushspec::PlushRigPose;

use crate::{BodyShape, Posture};

/// The upper body at one moment of some work with the hands. Angles are in degrees; an arm hangs at 0 and points ahead at -90.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Arms {
    /// When in the work, from 0 to 1.
    pub at: f32,
    pub right: [f32; 2],
    pub left: [f32; 2],
    /// How far the right and the left elbow bend.
    pub bend: [f32; 2],
    pub lean: f32,
    pub nod: f32,
    /// How deep the knees go, in shares of a leg.
    pub low: f32,
    /// How far a thing in the right hand tips ahead.
    pub tip: f32,
}

fn ease(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

impl Arms {
    /// Both arms and elbows at a moment, with the body upright.
    #[must_use]
    pub const fn new(at: f32, right: [f32; 2], left: [f32; 2], bend: [f32; 2]) -> Self {
        Self {
            at,
            right,
            left,
            bend,
            lean: 0.0,
            nod: 0.0,
            low: 0.0,
            tip: 0.0,
        }
    }

    /// The same arms on a body that leans, nods and goes low, with a thing that tips by `tip`.
    #[must_use]
    pub const fn body(self, [lean, nod, low]: [f32; 3], tip: f32) -> Self {
        Self {
            lean,
            nod,
            low,
            tip,
            ..self
        }
    }

    /// How the arms of `pose` hang, with a thing that tips by `tip`.
    #[must_use]
    pub const fn of(pose: &PlushRigPose, tip: f32) -> Self {
        let bend = [pose.elbow_r, pose.elbow_l];
        Self::new(0.0, pose.arm_r, pose.arm_l, bend).body([0.0; 3], tip)
    }

    /// `t` of the way to other arms, 0 to 1.
    #[must_use]
    pub fn toward(self, to: Self, t: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * t;
        let pair = |[a, b]: [f32; 2], [c, d]: [f32; 2]| [mix(a, c), mix(b, d)];
        Self {
            at: mix(self.at, to.at),
            right: pair(self.right, to.right),
            left: pair(self.left, to.left),
            bend: pair(self.bend, to.bend),
            lean: mix(self.lean, to.lean),
            nod: mix(self.nod, to.nod),
            low: mix(self.low, to.low),
            tip: mix(self.tip, to.tip),
        }
    }

    /// Work `progress` of the way through its moments in their order, starting from `rest` and ending there. A moment at 0 or at 1 gives way to the rest, and of two at one time the first is passed and the second goes on from there.
    #[must_use]
    pub fn sample(moments: &[Self], rest: Self, progress: f32) -> Self {
        let [mut before, last] = [0.0, 1.0].map(|at| Self { at, ..rest });
        if progress <= 0.0 {
            return before;
        }
        let within = |moment: &Self| moment.at > 0.0 && moment.at < 1.0;
        let moments = moments.iter().copied().filter(within);
        for next in moments.chain([last]) {
            if progress <= next.at {
                let share = (progress - before.at) / (next.at - before.at);
                return before.toward(next, ease(share));
            }
            before = next;
        }
        last
    }

    /// `pose` with these arms, bent forward and down over its own feet; `leg` is how long a leg is. A toy that lies keeps its legs and its place.
    #[must_use]
    pub fn on(self, shape: &BodyShape, pose: &PlushRigPose, leg: f32) -> PlushRigPose {
        let mut posture = Posture::standing(shape, pose);
        let pose = &mut posture.pose;
        (pose.arm_r, pose.arm_l) = (self.right, self.left);
        [pose.elbow_r, pose.elbow_l] = self.bend;
        pose.lean += self.lean;
        pose.head[0] += self.nod;
        if pose.lie.0 {
            return posture.pose;
        }
        pose.y -= self.low * leg;
        posture.grounded(shape)
    }
}

#[cfg(test)]
mod tests {
    #[cfg(not(target_family = "wasm"))]
    #[path = "../../../../plushspec/tests/conformance/cycles.rs"]
    mod cycles;
    #[cfg(not(target_family = "wasm"))]
    mod property_arms;
}
