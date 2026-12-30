use loom_render::{Mat4, Vec3};

use super::field::Field;
use crate::count::{mix, step};
use crate::pattern::{Bone, Pattern};
use plush_loom::BodyShape;

#[derive(Clone, Debug)]
pub(crate) struct Tape {
    pub(crate) unit: f32,
    pub(crate) shape: BodyShape,
    pub(crate) waist: f32,
    pub(crate) hip: f32,
    pub(crate) ankle: f32,
    pub(crate) reach: f32,
    pub(crate) head: Mat4,
    arm: Mat4,
    foot: Mat4,
    pub(crate) face: [f32; 3],
    pub(crate) brow: f32,
    pub(crate) eye: Vec3,
    slim: f32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Fit<'a> {
    pub(crate) field: &'a Field,
    pub(crate) tape: &'a Tape,
}

impl Tape {
    pub(crate) fn new(pattern: &Pattern, field: &Field) -> Self {
        let shape = pattern.shape();
        let hips = field.frame(Bone::Hips);
        let torso = hips.transform_point3(shape.torso.at);
        let rig = &pattern.rig;
        let marks = &pattern.face;
        let skull = shape.head.skull;
        let eye = &marks.eye;
        let half = eye.size * 0.5 * eye.backing.map_or(1.0, |(_, size)| size);
        let brow = marks.brow.map_or(eye.at.y + half, |brow| {
            (brow.at.y + brow.arch + brow.thick).max(eye.at.y + half)
        });
        let chin = -skull.y * 0.30;
        let low = marks
            .mouth
            .map_or(chin, |mouth| (mouth.at.y - mouth.open * 0.6).min(chin));
        let side = (eye.at.x + half).max(skull.x * 0.30) + skull.x * 0.05;
        Self {
            unit: field.unit,
            waist: torso.y - shape.torso.size.y * 0.14,
            ankle: field.frame(Bone::Foot).w_axis.y,
            hip: field.frame(Bone::Leg).w_axis.y,
            arm: field.frame(Bone::Arm).inverse(),
            reach: rig.upper_arm + rig.forearm,
            head: field.frame(Bone::Head).inverse(),
            foot: field.frame(Bone::Foot).inverse(),
            face: [
                f32::midpoint(brow, low),
                side,
                (brow - low) * 0.5 + skull.y * 0.045,
            ],
            brow: brow + 0.012 * field.unit,
            eye: eye.at.extend(half),
            slim: (shape.arm.size.x * 0.5 / (0.095 * field.unit)).clamp(0.5, 1.0),
            shape,
        }
    }
}

impl Fit<'_> {
    pub(crate) fn away(&self, p: Vec3, bones: &[Bone]) -> f32 {
        self.field.off(p, |kept| kept.whole(bones))
    }

    pub(crate) fn off_head(&self, p: Vec3) -> f32 {
        self.away(p, &[Bone::Head, Bone::Jaw])
    }

    pub(crate) fn neck(&self, p: Vec3, gap: f32) -> f32 {
        gap * self.tape.unit - self.off_head(p)
    }

    pub(crate) fn ears(&self, p: Vec3, gap: f32) -> f32 {
        gap * self.tape.unit - self.away(p, &[Bone::Ear])
    }

    pub(crate) fn armward(&self, p: Vec3) -> f32 {
        let arm = self.away(p, &[Bone::Arm, Bone::Fore]);
        self.away(p, &[Bone::Hips, Bone::Leg]) - arm
    }

    pub(crate) fn pit(&self, p: Vec3) -> f32 {
        let arm = self.away(p, &[Bone::Arm, Bone::Fore]);
        let off = (self.away(p, &[Bone::Hips]) - arm).abs();
        let below = p.y < self.field.frame(Bone::Arm).w_axis.y;
        if below {
            mix(0.12, 1.0, step(0.04, 0.20, off / self.tape.unit))
        } else {
            1.0
        }
    }

    pub(crate) fn cropped(&self, p: Vec3) -> f32 {
        let off = self.away(p, &[Bone::Ear]) - self.off_head(p);
        mix(0.42, 1.0, step(-0.02, 0.04, off / self.tape.unit))
    }

    pub(crate) fn snug(&self, p: Vec3, sleeve: f32) -> f32 {
        let down = self.along_arm(p) / self.tape.reach.max(1e-3);
        if down <= 0.0 {
            return 1.0;
        }
        let end = if sleeve > 0.0 {
            mix(1.0, 0.6, step(0.30, 0.0, sleeve - down))
        } else {
            1.0
        };
        let thin = self.tape.slim * end;
        if thin >= 1.0 {
            return 1.0;
        }
        mix(
            1.0,
            thin,
            step(-0.02, 0.05, self.armward(p) / self.tape.unit),
        )
    }

    pub(crate) fn along_arm(&self, p: Vec3) -> f32 {
        -self.tape.arm.transform_point3(p.with_x(p.x.abs())).y
    }

    pub(crate) fn over_sole(&self, p: Vec3) -> f32 {
        let foot = self.tape.shape.foot;
        let q = self.tape.foot.transform_point3(p.with_x(p.x.abs()));
        q.y - foot.at.y + foot.size.y * 0.5
    }
}

#[cfg(test)]
mod tests;
