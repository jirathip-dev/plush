use loom_render::Vec3;
use plushspec::PlushRigPose;

use super::bend::{Bend, DIALS, Dials};
use super::poser::{Around, Asked, How, Poser};
use super::settle::{Pulled, plus};
use super::way::{End, between};

const STILL: Dials = [0.0; DIALS];

impl Poser<'_> {
    pub(super) fn finish(&self, base: &PlushRigPose, all: &[Asked]) -> PlushRigPose {
        let asked = all.iter().filter(|own| own.amount > 0.0);
        let asked: Vec<Asked> = asked.copied().collect();
        let mut levels: Vec<f32> = asked.iter().map(|own| own.amount).collect();
        levels.sort_by(|a, b| b.total_cmp(a));
        levels.dedup();
        match levels.as_slice() {
            [] => base.clone(),
            levels => {
                let ends = self.ends(base, all, levels);
                let ends: Vec<(f32, End)> = levels.iter().copied().zip(ends).collect();
                match ends.as_slice() {
                    [(least, end)] if *least >= 1.0 => end.pose.clone(),
                    ends => self.eased(base, &asked, ends),
                }
            }
        }
    }

    fn eased(&self, base: &PlushRigPose, asked: &[Asked], ends: &[(f32, End)]) -> PlushRigPose {
        let mut middle = STILL;
        let mut to: Vec<Vec3> = asked.iter().map(|own| own.from).collect();
        let mut loose = 0.0_f32;
        let mut later = ends;
        while let [(least, held), rest @ ..] = later {
            later = rest;
            let next = rest.first().map_or(0.0, |(least, _)| *least);
            let share = least - next;
            middle = plus(&middle, &held.by, f64::from(share));
            let at = self.at(asked, &held.pose);
            for ((to, at), own) in to.iter_mut().zip(at).zip(asked) {
                *to += (at - own.from) * share;
            }
            let hold = share / (1.0 - next);
            let after = rest.iter().skip(1).map(|(least, _)| *least).chain([0.0]);
            for ((least, end), after) in rest.iter().zip(after) {
                let part = hold * (least - after) / next;
                let way = self.way(base, [held, end]);
                if way.leads() {
                    let bow = plus(&way.at(next), &between(&held.by, &end.by, next), -1.0);
                    middle = plus(&middle, &bow, f64::from(part));
                } else {
                    loose += part;
                }
            }
        }
        let bend = self.bend(base, asked);
        let own = self.at(asked, &bend.pose(&middle));
        for ((to, own), asked) in to.iter_mut().zip(own).zip(asked) {
            *to = own.lerp(*to, asked.amount * (1.0 - loose.min(1.0)));
        }
        bend.pose(&self.near(&bend, asked, (&middle, &to), How::Eased))
    }

    pub(super) fn near(
        &self,
        bend: &Bend,
        asked: &[Asked],
        (middle, to): (&Dials, &[Vec3]),
        how: How,
    ) -> Dials {
        let mut middle = *middle;
        let mut range = bend.range;
        for (ends, own) in range.iter_mut().zip(&mut middle) {
            let [low, high] = *ends;
            *own = own.max(low).min(high);
            *ends = ends.map(|end| end - *own);
        }
        let pulled = asked.iter().zip(to);
        let pulled = pulled.map(|(own, to)| Pulled::new(*to, own.amount, self.toy.arm()));
        let around = Around {
            bend,
            middle,
            range,
            pulled: pulled.collect(),
        };
        let by = self.settled(&around, asked, &STILL, how);
        plus(&middle, &by, 1.0)
    }
}
