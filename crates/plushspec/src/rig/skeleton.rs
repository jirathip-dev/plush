use super::frame::{DEGREES, Frame, euler, rx, ry, rz};
use super::pose::PlushRigPose;
use super::{PlushRigMark, PlushRigSpec};
use crate::body::math::{V3, mul, normalize, scale};
use std::collections::BTreeMap;

/// A posed skeleton in the plush's own space (BODY.md §1); sided arrays are `[L, R]`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PlushRigSkeleton {
    pub hips: Frame,
    pub head: Frame,
    pub arm: [Frame; 2],
    pub fore: [Frame; 2],
    pub leg: [Frame; 2],
    pub shin: [Frame; 2],
    pub shoe: [Frame; 2],
    pub tail: [[f32; 4]; 4],
    pub arm_root: [V3; 2],
    pub paw: [V3; 2],
    pub marks: BTreeMap<String, Vec<V3>>,
    pub bound_order: Vec<String>,
}

impl PlushRigSkeleton {
    #[must_use]
    pub fn elbow(&self) -> [V3; 2] {
        self.fore.map(|f| f.origin)
    }

    /// The named mark's points (a sided bone gives every left point, then every right one).
    #[must_use]
    pub fn mark(&self, name: &str) -> Vec<V3> {
        match name {
            "paw" => self.paw.to_vec(),
            "elbow" => self.elbow().to_vec(),
            "arm_root" => self.arm_root.to_vec(),
            "tail" => self.tail.iter().map(|t| [t[0], t[1], t[2]]).collect(),
            _ => self.marks.get(name).cloned().unwrap_or_default(),
        }
    }

    /// Points that bound the figure, in the rig's `bound` order.
    #[must_use]
    pub fn points(&self) -> Vec<V3> {
        self.bound_order.iter().flat_map(|n| self.mark(n)).collect()
    }

    #[must_use]
    pub(crate) fn frames(&self, bone: &str) -> Vec<Frame> {
        match bone {
            "hips" => vec![self.hips],
            "head" => vec![self.head],
            "leg" => self.leg.to_vec(),
            "shin" => self.shin.to_vec(),
            "shoe" => self.shoe.to_vec(),
            "leg.L" => vec![self.leg[0]],
            "leg.R" => vec![self.leg[1]],
            "shin.L" => vec![self.shin[0]],
            "shin.R" => vec![self.shin[1]],
            "shoe.L" => vec![self.shoe[0]],
            "shoe.R" => vec![self.shoe[1]],
            _ => vec![Frame::default()],
        }
    }
}

impl PlushRigSpec {
    /// Poses the skeleton; `yaw` and `pitch` turn the head on top of the pose.
    #[must_use]
    pub fn skeleton(&self, p: &PlushRigPose, yaw: f32, pitch: f32) -> PlushRigSkeleton {
        let mut sk = PlushRigSkeleton::default();
        let mut fig = Frame::t([0.0, p.y, 0.0]).then(&Frame::r(ry(p.view * DEGREES)));
        if p.lie.0 {
            fig = Frame::t(self.lie.offset)
                .then(&Frame::r(rz(self.lie.roll * DEGREES)))
                .then(&fig);
        }
        sk.hips = fig
            .then(&Frame::t(self.hips))
            .then(&Frame::r(euler(p.lean, 0.0, p.roll)));
        sk.head = sk
            .hips
            .then(&Frame::t(self.head))
            .then(&Frame::r(euler(p.head[0], p.head[1], p.head[2])))
            .then(&Frame::r(ry(yaw)))
            .then(&Frame::r(rx(pitch)));
        self.limb(&mut sk, 0, -1.0, p, &fig);
        self.limb(&mut sk, 1, 1.0, p, &fig);
        let tf = sk
            .hips
            .then(&Frame::t(self.tail_root))
            .then(&Frame::r(rx(p.tail * DEGREES)));
        sk.tail = self.tail.map(|t| {
            let q = tf.apply([t[0], t[1], t[2]]);
            [q[0], q[1], q[2], t[3]]
        });
        sk.arm_root = sk.arm.map(|a| a.apply(self.arm_root));
        sk.paw = sk.fore.map(|f| f.apply([0.0, -self.forearm, 0.0]));
        sk.marks = self
            .marks
            .iter()
            .map(|(n, m)| (n.clone(), placed(m, &sk)))
            .collect();
        sk.bound_order.clone_from(&self.bound);
        sk
    }

    fn limb(&self, sk: &mut PlushRigSkeleton, i: usize, s: f32, p: &PlushRigPose, fig: &Frame) {
        let (arm_angles, elbow, leg_angles, ank, knee) = if i == 0 {
            (p.arm_l, p.elbow_l, p.leg_l, p.ankle_l, p.knee_l)
        } else {
            (p.arm_r, p.elbow_r, p.leg_r, p.ankle_r, p.knee_r)
        };
        let shoulder = [s * self.shoulder[0], self.shoulder[1], self.shoulder[2]];
        let arm = sk.hips.then(&Frame::t(shoulder)).then(&Frame::r(euler(
            arm_angles[0],
            0.0,
            arm_angles[1],
        )));
        let fore = arm
            .then(&Frame::t([0.0, -self.upper_arm, 0.0]))
            .then(&Frame::r(rx(-elbow * DEGREES)));
        let hip = [s * self.hip_joint[0], self.hip_joint[1], self.hip_joint[2]];
        let leg =
            fig.then(&Frame::t(hip))
                .then(&Frame::r(euler(leg_angles[0], 0.0, leg_angles[1])));
        let shin = leg
            .then(&Frame::t(self.knee))
            .then(&Frame::r(rx(knee * DEGREES)));
        let shoe = shin.then(&Frame::t(self.ankle)).then(&Frame::r(euler(
            ank - leg_angles[0] - knee,
            s * p.splay,
            0.0,
        )));
        let slots = [
            &mut sk.arm,
            &mut sk.fore,
            &mut sk.leg,
            &mut sk.shin,
            &mut sk.shoe,
        ];
        for (slot, frame) in slots.into_iter().zip([arm, fore, leg, shin, shoe]) {
            if let Some(x) = slot.get_mut(i) {
                *x = frame;
            }
        }
    }
}

fn placed(mark: &PlushRigMark, sk: &PlushRigSkeleton) -> Vec<V3> {
    let frames = sk.frames(&mark.bone);
    if let (Some(dirs), Some(r)) = (&mark.directions, mark.radii) {
        let first = frames.first().copied().unwrap_or_default();
        return [-1.0_f32, 1.0]
            .iter()
            .flat_map(|s| {
                dirs.iter()
                    .map(move |d| first.apply(mul(normalize([d[0] * s, d[1], d[2]]), r)))
            })
            .collect();
    }
    let k = mark.scale.unwrap_or(1.0);
    frames
        .iter()
        .flat_map(|f| mark.points.iter().map(move |pt| f.apply(scale(*pt, k))))
        .collect()
}
