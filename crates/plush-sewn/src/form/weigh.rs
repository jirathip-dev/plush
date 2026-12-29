use loom_render::{Skin, Vec3};

use crate::count::{float, index, mix, step, whole};
use crate::form::field::Field;
use crate::form::joints::{RUNGS, joint};
use crate::pattern::{Bone, Pattern};

const REACH: f32 = 0.12;
pub(crate) const ANKLE: f32 = 0.05;

#[derive(Clone, Debug)]
pub(crate) struct Weigher<'a> {
    field: &'a Field,
    joints: [Bend; 3],
}

#[derive(Clone, Copy, Debug)]
struct Bend {
    link: Bone,
    at: Vec3,
    along: Vec3,
    half: f32,
}

impl Bend {
    fn share(&self, p: Vec3) -> f32 {
        step(-self.half, self.half, (p - self.at).dot(self.along))
    }
}

type Pull = (usize, f32);

fn ladder(link: Bone, right: bool, t: f32, share: f32) -> [Pull; 2] {
    let at = t * float(RUNGS);
    let low = whole(at, RUNGS - 1);
    let part = at - float(low);
    [
        (link.rung(right, low), share * (1.0 - part)),
        (link.rung(right, low + 1), share * part),
    ]
}

pub(crate) fn skin(pulls: impl IntoIterator<Item = Pull>) -> Skin {
    let mut all: Vec<Pull> = Vec::with_capacity(8);
    for (joint, share) in pulls {
        match all.iter_mut().find(|(own, _)| *own == joint) {
            Some((_, sum)) => *sum += share,
            None => all.push((joint, share)),
        }
    }
    all.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    all.truncate(4);
    let sum: f32 = all.iter().map(|(_, share)| share).sum();
    let mut skin = Skin::rigid(0);
    let slots = skin.joints.iter_mut().zip(&mut skin.weights);
    let filled = all.into_iter().map(Some).chain(std::iter::repeat(None));
    for ((joint, weight), pull) in slots.zip(filled) {
        let (own, share) = pull.unwrap_or((0, 0.0));
        *joint = u8::try_from(index(own)).unwrap_or(0);
        *weight = share / sum.max(1e-6);
    }
    skin
}

pub(crate) fn pulls(skin: &Skin) -> impl Iterator<Item = (usize, f32)> + use<> {
    let all = skin.joints.map(usize::from).into_iter().zip(skin.weights);
    all.filter(|(_, share)| *share > 0.0)
}

pub(crate) fn blended(a: Skin, b: Skin, by: f32) -> Skin {
    let share = |skin: Skin, by: f32| {
        let pulls = skin.joints.into_iter().zip(skin.weights);
        pulls.map(move |(joint, weight)| (usize::from(joint), weight * by))
    };
    skin(share(a, 1.0 - by).chain(share(b, by)))
}

pub(crate) fn rigid(bone: Bone, right: bool) -> Skin {
    skin([(joint(bone, right), 1.0)])
}

impl<'a> Weigher<'a> {
    pub(crate) fn new(field: &'a Field, pattern: &Pattern) -> Self {
        let rig = &pattern.rig;
        let bend = |link: Bone, half: f32| {
            let axis = |bone| -field.frame(bone).y_axis.truncate();
            Bend {
                link,
                at: field.frame(link).w_axis.truncate(),
                along: (axis(link.parent()) + axis(link)).normalize_or(Vec3::NEG_Y),
                half,
            }
        };
        let elbow = rig.upper_arm.min(rig.forearm) * 0.5;
        let knee = rig.knee[1].abs().min(rig.ankle[1].abs()) * 0.55;
        let tip = pattern.wing_fold * 0.3;
        Self {
            field,
            joints: [
                bend(Bone::Fore, elbow),
                bend(Bone::Shin, knee),
                bend(Bone::Tip, tip),
            ],
        }
    }

    pub(crate) fn unit(&self) -> f32 {
        self.field.unit
    }

    pub(crate) fn skin(&self, at: Vec3) -> Skin {
        self.skin_on(at, &Bone::ALL)
    }

    pub(crate) fn skin_on(&self, at: Vec3, worn: &[Bone]) -> Skin {
        let p = at.with_x(at.x.abs());
        let from = |bones: &[Bone]| {
            let own = |bone| bones.contains(&bone);
            self.field.from(at, |piece| own(piece.bone) && !piece.loose)
        };
        let unit = self.field.unit;
        let trunk = from(&[Bone::Hips]);
        let middle = step(0.0, 0.07 * unit, p.x);
        let along = p.distance(self.field.frame(Bone::Arm).w_axis.truncate()) / unit;
        let shoulder = mix(REACH, REACH * 0.7, step(0.10, 0.32, along));
        let limb = |link, bones: &[Bone], reach: f32, own: f32| {
            let own = if bones.iter().any(|bone| worn.contains(bone)) {
                own
            } else {
                0.0
            };
            let d = from(bones);
            (link, step(-reach * unit, reach * unit, trunk - d) * own, d)
        };
        let limbs = [
            limb(Bone::Head, &[Bone::Head, Bone::Jaw, Bone::Ear], 0.09, 1.0),
            limb(Bone::Tail, &[Bone::Tail], 0.08, 1.0),
            limb(Bone::Arm, &[Bone::Arm, Bone::Fore], shoulder, 1.0),
            limb(
                Bone::Leg,
                &[Bone::Leg, Bone::Shin, Bone::Foot],
                REACH * 0.9,
                middle,
            ),
            limb(Bone::Wing, &[Bone::Wing, Bone::Tip], 0.10, middle),
        ];
        let mut shares = limbs.map(|(link, t, d)| {
            let others = limbs.iter().filter(|(own, t, _)| *own != link && *t > 0.0);
            let other = others.fold(f32::MAX, |least, (.., d)| least.min(*d));
            (link, t, t * t * step(-0.06 * unit, 0.06 * unit, other - d))
        });
        shares.sort_by(|a, b| b.2.total_cmp(&a.2));
        let [(first, most, own), (second, less, other), ..] = shares;
        let share = other / (own + other).max(1e-9);
        let mut pulls = self.limb(first, at, most, 1.0 - share);
        if !(..=0.01).contains(&share) {
            pulls.extend(self.limb(second, at, less, share));
        }
        skin(pulls)
    }

    fn limb(&self, root: Bone, at: Vec3, t: f32, share: f32) -> Vec<Pull> {
        let (right, p) = (at.x >= 0.0, at.with_x(at.x.abs()));
        let seam = |bone: Bone, reach: f32| {
            let d = self.field.seam(at, |own| own == bone);
            step(reach, -reach, d / self.field.unit)
        };
        let [elbow, knee, tip] = &self.joints;
        let further = match root {
            Bone::Head => {
                let ear = (Bone::Ear, seam(Bone::Ear, 0.05));
                let jaw = (Bone::Jaw, seam(Bone::Jaw, 0.025));
                let most = [ear, jaw].into_iter().max_by(|a, b| a.1.total_cmp(&b.1));
                most.into_iter().collect()
            }
            Bone::Arm => vec![(elbow.link, elbow.share(p))],
            Bone::Wing => vec![(tip.link, tip.share(p))],
            Bone::Leg => vec![
                (knee.link, knee.share(p)),
                (Bone::Foot, seam(Bone::Foot, ANKLE)),
            ],
            _ => Vec::new(),
        };
        let mut pulls = Vec::with_capacity(6);
        pulls.extend(ladder(root, right, t, share));
        for (link, t) in further.into_iter().filter(|(_, t)| *t > 0.0) {
            let whole = (t * 4.0).min(1.0);
            for (_, pull) in &mut pulls {
                *pull *= 1.0 - whole;
            }
            pulls.extend(ladder(link, right, t, share * whole));
        }
        pulls
    }
}

#[cfg(test)]
mod tests;
