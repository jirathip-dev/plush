use loom_render::Vec3;
use plushspec::rig::{PlushRigLie, PlushRigSpec};

use crate::pattern::FaceMarks;
use crate::pattern::{Bone, Form, Pattern, Piece};
use crate::stuff::Stuff;

/// A biped's proportions in metres. Everything else about its rig and limbs follows from them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Build {
    /// The head's full size.
    pub head: Vec3,
    pub torso: Vec3,
    /// How much of the head's height sinks into the body, 0 to 1.
    pub sunk: f32,
    /// An arm's length, and its radius at the shoulder and at the paw.
    pub arm: [f32; 3],
    /// A leg's length from hip to ankle, and its radius at both.
    pub leg: [f32; 3],
    pub foot: Vec3,
    /// The corners of the body and head: 0 a ball, 1 a rounded block.
    pub square: f32,
}

impl Default for Build {
    fn default() -> Self {
        Self {
            head: Vec3::new(0.82, 0.74, 0.74),
            torso: Vec3::new(0.68, 0.78, 0.58),
            sunk: 0.16,
            arm: [0.44, 0.105, 0.115],
            leg: [0.30, 0.13, 0.12],
            foot: Vec3::new(0.25, 0.17, 0.36),
            square: 0.0,
        }
    }
}

struct Heights {
    ankle: f32,
    hip: f32,
    bottom: f32,
    hips: f32,
}

impl Build {
    fn cleaned(self) -> Self {
        let within = |x: f32| {
            if x.is_finite() {
                x.clamp(0.02, 5.0)
            } else {
                0.1
            }
        };
        let size = |v: Vec3| Vec3::from(v.to_array().map(within));
        Self {
            head: size(self.head),
            torso: size(self.torso),
            sunk: crate::count::finite(self.sunk, 0.0).clamp(-0.5, 0.9),
            arm: self.arm.map(within),
            leg: self.leg.map(within),
            foot: size(self.foot),
            square: crate::count::finite(self.square, 0.0).clamp(0.0, 1.0),
        }
    }

    fn heights(&self) -> Heights {
        let [long, thick, _] = self.leg;
        let ankle = self.foot.y * 0.5;
        let hip = ankle + long;
        let bottom = hip - thick * 0.9;
        Heights {
            ankle,
            hip,
            bottom,
            hips: bottom + self.torso.y * 0.36,
        }
    }

    /// The rig these proportions stand on.
    #[must_use]
    pub fn rig(&self) -> PlushRigSpec {
        let own = self.cleaned();
        let heights = own.heights();
        let [reach, shoulder, _] = own.arm;
        let [long, thick, _] = own.leg;
        let up = 0.27_f32;
        let wide = own.torso.x * 0.5 * (1.0 - 4.0 * up * up).sqrt();
        let top = heights.bottom + own.torso.y - heights.hips;
        let high = top + own.head.y * (0.5 - own.sunk);
        let back = -own.torso.z * 0.42;
        let low = heights.bottom + own.torso.y * 0.22 - heights.hips;
        PlushRigSpec {
            hips: [0.0, heights.hips, 0.0],
            head: [0.0, high, 0.02],
            shoulder: [
                wide - shoulder * 0.45,
                heights.bottom + own.torso.y * (0.5 + up) - heights.hips,
                0.02,
            ],
            arm_root: [0.0, -0.04, 0.0],
            hip_joint: [(own.torso.x * 0.25).max(thick + 0.012), heights.hip, 0.0],
            knee: [0.0, -0.52 * long, 0.02],
            ankle: [0.0, -0.48 * long, -0.02],
            tail_root: [0.0, low, back],
            upper_arm: reach * 0.5,
            forearm: reach * 0.5,
            tail: [0.02, 0.06, 0.10, 0.14].map(|far| [0.0, 0.0, -far, 0.06]),
            lie: PlushRigLie {
                offset: [0.0, own.torso.x * 0.5, 0.0],
                roll: 90.0,
            },
            marks: std::collections::BTreeMap::new(),
            bound: Vec::new(),
        }
    }

    fn mass(&self, bone: Bone, at: Vec3, size: Vec3) -> Piece {
        let form = if self.square > 0.0 {
            Form::Block {
                size,
                round: size.min_element() * 0.5 * (1.0 - 0.55 * self.square),
            }
        } else {
            Form::Ball(size)
        };
        Piece::new(bone, at, form)
    }

    fn pieces(&self, rig: &PlushRigSpec) -> Vec<Piece> {
        let heights = self.heights();
        let [_, shoulder, paw] = self.arm;
        let [_, thick, thin] = self.leg;
        let soft = 0.09 * self.torso.y;
        let elbow = f32::midpoint(shoulder, paw);
        let middle = Vec3::Y * (heights.bottom + self.torso.y * 0.5 - heights.hips);
        let down = |by: f32| Vec3::new(0.0, -by, 0.0);
        let foot = Vec3::new(0.0, self.foot.y * 0.5 - heights.ankle, self.foot.z * 0.17);
        vec![
            self.mass(Bone::Hips, middle, self.torso),
            self.mass(Bone::Head, Vec3::ZERO, self.head)
                .blend(soft * 0.6),
            Piece::bar(
                Bone::Arm,
                Vec3::ZERO,
                down(rig.upper_arm),
                [shoulder, elbow],
            )
            .blend(soft),
            Piece::bar(Bone::Fore, Vec3::ZERO, down(rig.forearm), [elbow, paw]).blend(0.03),
            Piece::ball(
                Bone::Fore,
                down(rig.forearm),
                Vec3::new(2.2, 2.4, 2.4) * paw,
            )
            .blend(0.04),
            Piece::bar(
                Bone::Leg,
                Vec3::ZERO,
                Vec3::from(rig.knee),
                [thick, f32::midpoint(thick, thin)],
            )
            .blend(soft * 0.8),
            Piece::bar(
                Bone::Shin,
                Vec3::ZERO,
                Vec3::from(rig.ankle),
                [f32::midpoint(thick, thin), thin],
            )
            .blend(0.03),
            Piece::ball(Bone::Foot, foot, self.foot).blend(0.05),
        ]
    }

    /// A bare body of these proportions, all of `stuff`, with a plain face.
    #[must_use]
    pub fn pattern(&self, stuff: Stuff) -> Pattern {
        let own = self.cleaned();
        let rig = own.rig();
        Pattern {
            pieces: own.pieces(&rig),
            stuff,
            patches: Vec::new(),
            seams: None,
            face: FaceMarks::on(own.head),
            ear: Vec3::new(own.head.x * 0.35, own.head.y * 0.35, 0.0),
            jaw: Vec3::new(0.0, -own.head.y * 0.1, own.head.z * 0.4),
            wing: Vec3::new(own.torso.x * 0.44, own.torso.y * 0.30, -own.torso.z * 0.12),
            wing_fold: 0.3,
            wing_out: 0.18,
            hair: None,
            weight: 0.5,
            rig,
        }
    }
}
