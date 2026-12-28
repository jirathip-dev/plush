use loom_render::{Mat4, Vec3};
use plushspec::PlushRigPose;

use super::poser::{Asked, Poser};
use super::{Contact, Meeting, Sewn};
use plush_loom::Look;

/// How one meeting stands in a finished pose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Met {
    /// Where the toy's own place is now, in the world.
    pub at: Vec3,
    /// How far that is from where it was to be, in metres. What is left of it from `arrive` to `leave` is out of reach.
    pub gap: f32,
    /// How much the meeting counts now, as [`super::When::amount`] tells; 0 for one with a broken number.
    pub amount: f32,
}

/// A pose with its last bit done, and how near each place came, in the order asked.
#[derive(Clone, Debug, PartialEq)]
pub struct Finished {
    pub pose: PlushRigPose,
    pub met: Vec<Met>,
}

impl Sewn {
    /// `pose` with its last bit done at `seconds` of the author's clock: each meeting's place is brought to its point by a little more bend of the limbs, body and head, within what the joints allow, and what no meeting needs stays. `place` is the toy's place in the world. It keeps nothing between two calls, so one moment always has the same pose, whatever was asked before it.
    #[must_use]
    pub fn finished(
        &self,
        pose: &PlushRigPose,
        look: &Look,
        place: Mat4,
        meetings: &[Meeting],
        seconds: f32,
    ) -> Finished {
        let poser = Poser { toy: self, look };
        let inside = place.inverse();
        let goals = meetings.iter().map(|own| inside.transform_point3(own.to));
        let goals: Vec<Vec3> = goals.collect();
        let contacts: Vec<&Contact> = meetings.iter().map(|own| &own.contact).collect();
        let all = poser.own(&contacts, pose);
        let still = poser.places(&all, pose);
        let amount = |((own, goal), at): ((&Meeting, &Vec3), &Vec3)| {
            let sound = goal.is_finite() && at.is_finite();
            if sound { own.when.amount(seconds) } else { 0.0 }
        };
        let amounts = meetings.iter().zip(&goals).zip(&still).map(amount);
        let amounts: Vec<f32> = amounts.collect();
        let each = contacts.iter().zip(&goals).zip(&still).zip(&amounts);
        let each = each.zip(meetings).enumerate();
        let asked = each.map(|(index, ((((contact, to), from), amount), own))| Asked {
            contact,
            from: *from,
            to: *to,
            amount: *amount,
            span: own.when.span(),
            index,
        });
        let sound = asked.filter(|own| own.to.is_finite() && own.from.is_finite());
        let asked: Vec<Asked> = sound.collect();
        let pose = poser.finish(pose, &asked);
        let now = poser.places(&poser.own(&contacts, &pose), &pose);
        let met = now.into_iter().zip(meetings).zip(amounts);
        let met = met.map(|((at, own), amount)| {
            let at = place.transform_point3(at);
            let gap = at.distance(own.to);
            let gap = if gap.is_finite() { gap } else { f32::INFINITY };
            Met { at, gap, amount }
        });
        Finished {
            met: met.collect(),
            pose,
        }
    }

    pub(super) fn arm(&self) -> f32 {
        let rig = &self.doll.pattern.rig;
        let long = rig.upper_arm.abs() + rig.forearm.abs();
        if long.is_finite() {
            long.max(0.02)
        } else {
            0.5
        }
    }
}
