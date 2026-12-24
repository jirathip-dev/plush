use loom_render::{Mat4, Vec3};

use crate::count::{float, mirrored};
use crate::doll::Doll;
use crate::pattern::{Bone, Form};

pub(super) struct Posed<'a> {
    pub(super) doll: &'a Doll,
    middle: Vec3,
    parts: Vec<(Bone, Mat4, bool)>,
    laps: Vec<(Vec3, Form)>,
}

impl<'a> Posed<'a> {
    pub(super) fn new(doll: &'a Doll, on: &[Bone], motion: &impl Fn(Bone, bool) -> Mat4) -> Self {
        let sides = on.iter().copied();
        let parts = sides.flat_map(|bone| {
            let both = [true, false].into_iter();
            both.filter(move |right| *right || bone.paired())
                .map(move |right| (bone, motion(bone, right).inverse(), !right))
        });
        let hips = motion(Bone::Hips, false);
        let middle = hips.transform_point3(doll.field.frame(Bone::Hips).w_axis.truncate());
        let laps = [true, false]
            .into_iter()
            .flat_map(|right| [-0.32, 0.32].map(|aside| lap(doll, aside, right, motion)));
        Self {
            doll,
            middle,
            parts: parts.collect(),
            laps: laps.filter(|_| on.contains(&Bone::Foot)).collect(),
        }
    }

    pub(super) fn out(&self, p: Vec3) -> Vec3 {
        (p - self.middle).with_y(0.0).normalize_or(Vec3::Z)
    }

    fn distance(&self, p: Vec3, most: f32) -> f32 {
        let laps = self.laps.iter();
        let most = laps.fold(most, |d, (from, form)| d.min(form.distance(p - *from)));
        let parts = self.parts.iter();
        parts.fold(most, |d, part| self.near(part, p, d))
    }

    fn near(&self, (bone, undo, left): &(Bone, Mat4, bool), p: Vec3, most: f32) -> f32 {
        let q = undo.transform_point3(p);
        let q = if *left { mirrored(q) } else { q };
        most.min(self.doll.field.part(*bone, q, most))
    }

    fn legs(&self, p: Vec3, most: f32) -> f32 {
        let laps = self.laps.iter();
        let most = laps.fold(most, |d, (from, form)| d.min(form.distance(p - *from)));
        let legs = self.parts.iter();
        let legs = legs.filter(|(bone, _, _)| matches!(bone, Bone::Foot | Bone::Shin));
        legs.fold(most, |d, part| self.near(part, p, d))
    }

    pub(super) fn lift(&self, p: Vec3, off: f32) -> f32 {
        const STEPS: usize = 14;
        let top = self.middle.y + 0.12 * self.doll.field.unit;
        let tall = top - p.y;
        for step in 0..STEPS {
            let y = top - tall * float(step) / float(STEPS);
            let d = self.legs(p.with_y(y), off);
            if d < off {
                return (y + off - d - p.y).max(0.0);
            }
        }
        0.0
    }

    pub(super) fn push(&self, p: Vec3, off: f32) -> Vec3 {
        let d = self.distance(p, off);
        if d >= off {
            return Vec3::ZERO;
        }
        let h = 0.01 * self.doll.field.unit;
        let rise = |by: Vec3| self.distance(p + by * h, off + 2.0 * h) - d;
        let slope = Vec3::new(rise(Vec3::X), rise(Vec3::Y), rise(Vec3::Z));
        let slope = slope.normalize_or(Vec3::ZERO);
        let aside = slope.with_y(slope.y.max(0.0)).normalize_or(self.out(p));
        aside * (off - d)
    }
}

fn lap(doll: &Doll, aside: f32, right: bool, motion: &impl Fn(Bone, bool) -> Mat4) -> (Vec3, Form) {
    let (foot, leg) = (doll.tape.shape.foot, doll.tape.shape.leg);
    let end = foot.size.y * 0.55;
    let toes = foot.at + foot.size * Vec3::new(aside, 0.1, 0.5) - Vec3::Z * end * 0.5;
    let own = |v: Vec3| if right { v } else { mirrored(v) };
    let on = |bone: Bone, p: Vec3| {
        let rest = doll.field.frame(bone).transform_point3(p);
        motion(bone, right).transform_point3(own(rest))
    };
    let from = on(Bone::Leg, Vec3::ZERO);
    let form = Form::Bar {
        to: on(Bone::Foot, toes) - from,
        from: leg.size.x.min(leg.size.z) * 0.25,
        end,
    };
    (from, form)
}
