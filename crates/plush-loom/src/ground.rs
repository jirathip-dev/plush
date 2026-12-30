use loom_render::{Mat4, Vec3};
use plushspec::PlushRigPose;

use crate::articulated::{BodyShape, Look, PartSlot, extent};
use crate::gesture::swing;
use crate::leg::{reach, straight};
use crate::{Idle, Lump};

const STEP_LIFT: f32 = 0.35;

/// Where an ankle is held, and the foot's pitch in degrees.
#[derive(Clone, Copy, Debug)]
pub struct Ankle {
    pub at: Vec3,
    pub pitch: f32,
}

/// A pose with both ankles held in place; `sink` lowers the body until it rests on the ground.
#[derive(Clone, Debug)]
pub struct Posture {
    pub pose: PlushRigPose,
    pub sink: f32,
    pub ankles: [Ankle; 2],
}

impl Posture {
    /// `base` with its feet where they stand.
    #[must_use]
    pub fn standing(shape: &BodyShape, base: &PlushRigPose) -> Self {
        let flat = PlushRigPose {
            view: 0.0,
            ..base.clone()
        };
        let [l, r] = shape.rig.skeleton(&flat, 0.0, 0.0).shoe;
        let ankle = |at: [f32; 3], pitch| Ankle {
            at: Vec3::from(at),
            pitch,
        };
        Self {
            pose: base.clone(),
            sink: 0.0,
            ankles: [ankle(l.origin, base.ankle_l), ankle(r.origin, base.ankle_r)],
        }
    }

    pub(crate) fn toward(&self, to: &Self, t: f32) -> Self {
        let arc = 4.0 * t * (1.0 - t) * STEP_LIFT;
        let step = |a: Ankle, b: Ankle| {
            let lift = Vec3::Y * arc * (b.at - a.at).with_y(0.0).length();
            Ankle {
                at: a.at.lerp(b.at, t) + lift,
                pitch: a.pitch + (b.pitch - a.pitch) * t,
            }
        };
        let ([al, ar], [bl, br]) = (self.ankles, to.ankles);
        Self {
            pose: swing(&self.pose, &to.pose, t),
            sink: self.sink + (to.sink - self.sink) * t,
            ankles: [step(al, bl), step(ar, br)],
        }
    }

    /// The pose with its legs bent to reach the held ankles.
    #[must_use]
    pub fn grounded(mut self, shape: &BodyShape) -> PlushRigPose {
        let base = self.pose.y;
        if self.sink != 0.0 {
            self.pose.y = base + (resting_height(shape, &self.pose) - base) * self.sink;
        }
        let [l, r] = self.ankles;
        let (leg, knee, ankle) = legs(shape, &self.pose, l, -1.0, self.pose.knee_l);
        (self.pose.leg_l, self.pose.knee_l, self.pose.ankle_l) = (leg, knee, ankle);
        let (leg, knee, ankle) = legs(shape, &self.pose, r, 1.0, self.pose.knee_r);
        (self.pose.leg_r, self.pose.knee_r, self.pose.ankle_r) = (leg, knee, ankle);
        self.pose
    }
}

pub(crate) fn sole(foot: Lump, pitch: f32) -> f32 {
    let turn = Mat4::from_rotation_x(pitch.to_radians());
    extent(&turn, foot.size, Vec3::Y) - turn.transform_vector3(foot.at).y
}

fn resting_height(shape: &BodyShape, pose: &PlushRigPose) -> f32 {
    let look = Look {
        idle: Idle {
            breath: 1.0,
            ..Idle::default()
        },
        ..Look::default()
    };
    let raised = PlushRigPose {
        y: 0.0,
        ..pose.clone()
    };
    let hip = shape.rig.hip_joint[1] - shape.leg.size.x * 0.5;
    let frame = shape.articulate(&raised, &look);
    let body = frame
        .parts
        .iter()
        .filter(|part| !matches!(part.slot, PartSlot::Leg | PartSlot::Foot));
    -body
        .map(|part| part.local.w_axis.y - extent(&part.local, part.size, Vec3::Y))
        .fold(hip, f32::min)
}

fn legs(
    shape: &BodyShape,
    pose: &PlushRigPose,
    ankle: Ankle,
    side: f32,
    knee: f32,
) -> ([f32; 2], f32, f32) {
    let rig = &shape.rig;
    let (thigh, shin) = (Vec3::from(rig.knee), Vec3::from(rig.ankle));
    let [x, y, z] = rig.hip_joint;
    let joint = Vec3::new(side * x, y + pose.y, z);
    let bend = if knee.to_radians() < straight(thigh, shin) {
        -1.0
    } else {
        1.0
    };
    let [pitch, roll, knee] = reach(thigh, shin, ankle.at - joint, bend).map(f32::to_degrees);
    ([pitch, roll], knee, ankle.pitch)
}

#[cfg(test)]
mod tests {
    #[cfg(not(target_family = "wasm"))]
    mod property_ground;
}
