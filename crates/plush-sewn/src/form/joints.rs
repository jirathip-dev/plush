use loom_render::{Mat4, Vec3};
use plushspec::rig::PlushRigPose;

use crate::count::{finite, float, mirrored, mix, step};
use crate::pattern::{Bone, Pattern};
use plush_loom::{Look, frame_mat4};

const BONES: usize = 20;
pub(crate) const RUNGS: usize = 4;
const LINKS: usize = 19;
pub(crate) const BODY: usize = BONES + LINKS * (RUNGS - 1);

pub(crate) const JAW: f32 = 0.42;
const DRAWN: f32 = 0.38;
pub(crate) const JAW_REST: f32 = 0.0;
const WING_REST: f32 = 0.62;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Link {
    Neck,
    Jaw,
    Tail,
    Ear,
    Shoulder,
    Elbow,
    Hip,
    Knee,
    Ankle,
    Wing,
    Tip,
}

impl Link {
    pub(super) const ALL: [Self; 11] = [
        Self::Neck,
        Self::Jaw,
        Self::Tail,
        Self::Ear,
        Self::Shoulder,
        Self::Elbow,
        Self::Hip,
        Self::Knee,
        Self::Ankle,
        Self::Wing,
        Self::Tip,
    ];

    pub(super) const fn ends(self) -> (Bone, Bone) {
        match self {
            Self::Neck => (Bone::Hips, Bone::Head),
            Self::Jaw => (Bone::Head, Bone::Jaw),
            Self::Tail => (Bone::Hips, Bone::Tail),
            Self::Ear => (Bone::Head, Bone::Ear),
            Self::Shoulder => (Bone::Hips, Bone::Arm),
            Self::Elbow => (Bone::Arm, Bone::Fore),
            Self::Hip => (Bone::Hips, Bone::Leg),
            Self::Knee => (Bone::Leg, Bone::Shin),
            Self::Ankle => (Bone::Shin, Bone::Foot),
            Self::Wing => (Bone::Hips, Bone::Wing),
            Self::Tip => (Bone::Wing, Bone::Tip),
        }
    }

    fn first(self) -> usize {
        let before = Self::ALL.iter().take_while(|link| **link != self);
        before
            .map(|link| if link.ends().1.paired() { 2 } else { 1 })
            .sum()
    }

    pub(crate) fn rung(self, right: bool, rung: usize) -> usize {
        let (parent, child) = self.ends();
        if rung == 0 {
            joint(parent, right)
        } else if rung >= RUNGS {
            joint(child, right)
        } else {
            let side = usize::from(right && child.paired());
            BONES + (self.first() + side) * (RUNGS - 1) + rung - 1
        }
    }
}

pub(crate) fn joint(bone: Bone, right: bool) -> usize {
    let first = match bone {
        Bone::Hips => 0,
        Bone::Head => 1,
        Bone::Jaw => 2,
        Bone::Tail => 3,
        Bone::Ear => 4,
        Bone::Arm => 6,
        Bone::Fore => 8,
        Bone::Leg => 10,
        Bone::Shin => 12,
        Bone::Foot => 14,
        Bone::Wing => 16,
        Bone::Tip => 18,
    };
    first + usize::from(right && bone.paired())
}

pub(crate) fn bone_of(slot: usize) -> Option<(Bone, bool)> {
    let sides = |bone: Bone| [false, true].map(|right| (bone, right && bone.paired()));
    let mut bones = Bone::ALL.into_iter().flat_map(sides);
    bones
        .find(|(bone, right)| joint(*bone, *right) == slot)
        .or_else(|| {
            let steps = (1..RUNGS).flat_map(|rung| Link::ALL.map(|link| (link, rung)));
            let mut steps = steps.flat_map(|(link, rung)| {
                let (parent, child) = link.ends();
                let near = if rung < RUNGS / 2 { parent } else { child };
                [false, true].map(|right| (link.rung(right, rung), near, right))
            });
            let (_, bone, right) = steps.find(|(own, ..)| *own == slot)?;
            Some((bone, right && bone.paired()))
        })
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Frames {
    at: Vec<Mat4>,
    pub(crate) stand: Mat4,
}

impl Frames {
    pub(crate) fn of(pattern: &Pattern, pose: &PlushRigPose, look: &Look) -> Self {
        let rig = &pattern.rig;
        let sk = rig.skeleton(pose, 0.0, 0.0);
        let unit = |x: f32| finite(x, 0.0).clamp(0.0, 1.0);
        let breath = 1.0 + finite(look.idle.breath, 0.0).clamp(-1.0, 1.0) * 0.012;
        let sway = finite(look.idle.sway, 0.0).clamp(-1.0, 1.0);
        let still = frame_mat4(&sk.hips);
        let hips = still * Mat4::from_scale(Vec3::new(breath, 1.0, breath));
        let head = frame_mat4(&sk.head);
        let mut at = vec![Mat4::IDENTITY; BONES];
        let mut set = |bone, right, frame: Mat4| {
            if let Some(slot) = at.get_mut(joint(bone, right)) {
                *slot = frame;
            }
        };
        set(Bone::Hips, false, hips);
        set(Bone::Head, false, head);
        let open = JAW * pattern.face.reach.answer(look).open;
        let jaw = Mat4::from_translation(pattern.jaw) * Mat4::from_rotation_x(open);
        set(Bone::Jaw, false, head * jaw);
        let tail = Mat4::from_translation(Vec3::from(rig.tail_root))
            * Mat4::from_rotation_x(pose.tail.to_radians())
            * Mat4::from_rotation_y(sway * 0.16);
        set(Bone::Tail, false, still * tail);
        let flick = finite(look.ear_bounce, 0.0).clamp(-0.2, 0.2) * -5.0;
        let spread = unit(look.wing_spread);
        for right in [false, true] {
            let side = if right { 1.0 } else { -1.0 };
            let on = |p: Vec3| Mat4::from_translation(if right { p } else { mirrored(p) });
            let ear = on(pattern.ear) * Mat4::from_rotation_x(flick);
            set(Bone::Ear, right, head * ear);
            let limbs = [
                (Bone::Arm, &sk.arm),
                (Bone::Fore, &sk.fore),
                (Bone::Leg, &sk.leg),
                (Bone::Shin, &sk.shin),
                (Bone::Foot, &sk.shoe),
            ];
            for (bone, [left, own]) in limbs {
                set(bone, right, frame_mat4(if right { own } else { left }));
            }
            let wing = still
                * on(pattern.wing)
                * Mat4::from_rotation_y(side * mix(-1.05, -0.25, spread))
                * Mat4::from_rotation_z(side * mix(pattern.wing_out, 1.75, spread));
            set(Bone::Wing, right, wing);
            let tip = Mat4::from_translation(Vec3::NEG_Y * pattern.wing_fold)
                * Mat4::from_rotation_z(side * 0.5 * (spread - WING_REST));
            set(Bone::Tip, right, wing * tip);
        }
        let lean = Mat4::from_translation(Vec3::from(rig.hips))
            * Mat4::from_rotation_x(pose.lean.to_radians())
            * Mat4::from_rotation_z(pose.roll.to_radians());
        let stand = still * lean.inverse();
        Self { at, stand }
    }

    pub(crate) fn rest(pattern: &Pattern) -> Self {
        let pose = PlushRigPose {
            view: 0.0,
            splay: 14.0,
            arm_l: [-34.0, -74.0],
            arm_r: [-34.0, 74.0],
            leg_l: [0.0, -9.0],
            leg_r: [0.0, 9.0],
            ..PlushRigPose::default()
        };
        let mut look = Look {
            wing_spread: WING_REST,
            ..Look::default()
        };
        look.face.open = JAW_REST;
        Self::of(pattern, &pose, &look)
    }

    pub(crate) fn bone(&self, bone: Bone, right: bool) -> Mat4 {
        let slot = self.at.get(joint(bone, right));
        slot.copied().unwrap_or(Mat4::IDENTITY)
    }

    pub(crate) fn turn(&mut self, bone: Bone, right: bool, by: Mat4) {
        if let Some(slot) = self.at.get_mut(joint(bone, right)) {
            *slot *= by;
        }
    }

    pub(crate) fn lift_wing(&mut self, right: bool, by: f32) {
        let wing = self.bone(Bone::Wing, right);
        let turned = wing * Mat4::from_rotation_x(by) * wing.inverse();
        for bone in [Bone::Wing, Bone::Tip] {
            if let Some(slot) = self.at.get_mut(joint(bone, right)) {
                *slot = turned * *slot;
            }
        }
    }

    pub(crate) fn origin(&self, bone: Bone, right: bool) -> Vec3 {
        self.bone(bone, right).w_axis.truncate()
    }

    pub(crate) fn palette(&self, rest: &Self) -> Vec<Mat4> {
        let moved = self.at.iter().zip(&rest.at);
        let mut palette: Vec<Mat4> = moved.map(|(now, was)| *now * was.inverse()).collect();
        for link in Link::ALL {
            let (parent, child) = link.ends();
            let sides: &[bool] = if child.paired() {
                &[false, true]
            } else {
                &[false]
            };
            for &right in sides {
                let own = |slot: usize| palette.get(slot).copied().unwrap_or(Mat4::IDENTITY);
                let ends = [own(joint(parent, right)), own(joint(child, right))];
                let steps: [Mat4; RUNGS - 1] =
                    std::array::from_fn(|rung| self.between(rest, (link, right), ends, rung + 1));
                palette.extend(steps);
            }
        }
        palette
    }

    pub(super) fn between(
        &self,
        rest: &Self,
        (link, right): (Link, bool),
        ends: [Mat4; 2],
        rung: usize,
    ) -> Mat4 {
        let raised = if link == Link::Shoulder {
            let down = -self.bone(Bone::Arm, right).y_axis.truncate();
            let hips = self.bone(Bone::Hips, false).y_axis.truncate();
            step(0.1, 0.9, down.dot(hips))
        } else {
            0.0
        };
        let t = float(rung) / float(RUNGS);
        let drawn = 1.0 - DRAWN * raised * 4.0 * t * (1.0 - t);
        between(ends, rest.origin(link.ends().1, right), t, drawn)
    }
}

fn between([from, to]: [Mat4; 2], pivot: Vec3, t: f32, drawn: f32) -> Mat4 {
    let (_, first, _) = from.to_scale_rotation_translation();
    let (_, last, _) = to.to_scale_rotation_translation();
    let at = from
        .transform_point3(pivot)
        .lerp(to.transform_point3(pivot), t);
    Mat4::from_scale_rotation_translation(Vec3::splat(drawn), first.slerp(last, t), at)
        * Mat4::from_translation(-pivot)
}

#[cfg(test)]
pub(super) mod tests;
