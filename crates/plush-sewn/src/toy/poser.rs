use loom_render::{Mat4, Vec3};
use plushspec::PlushRigPose;

use super::bend::{Bend, DIALS, Dials};
use super::contact::Pull;
use super::search::Search;
use super::settle::{ALONG, FIRM, Pulled, Settling, plus};
use super::{Contact, Sewn};
use crate::face::FACE;
use crate::form::joints::{BODY, Frames};
use crate::form::moved::Part;
use crate::pattern::Bone;
use plush_loom::Look;

pub(super) struct Own {
    parts: Vec<(Pull, Ride)>,
}

#[derive(Clone, Copy)]
enum Ride {
    Own(Part),
    With(Part, Mat4),
    Hung(Part, Mat4),
}

#[derive(Clone, Copy)]
pub(super) struct Asked<'a> {
    pub(super) contact: &'a Contact,
    pub(super) from: Vec3,
    pub(super) to: Vec3,
    pub(super) amount: f32,
    pub(super) span: [f32; 2],
    pub(super) index: usize,
}

#[derive(Clone, Copy)]
pub(super) enum How {
    Whole,
    Eased,
    Beside,
    Along,
}

pub(super) struct Around<'a> {
    pub(super) bend: &'a Bend<'a>,
    pub(super) middle: Dials,
    pub(super) range: [[f64; 2]; DIALS],
    pub(super) pulled: Vec<Pulled>,
}

impl Around<'_> {
    pub(super) fn pose(&self, by: &Dials) -> PlushRigPose {
        self.bend.pose(&plus(by, &self.middle, 1.0))
    }
}

pub(super) struct Poser<'a> {
    pub(super) toy: &'a Sewn,
    pub(super) look: &'a Look,
}

impl Poser<'_> {
    fn frames(&self, pose: &PlushRigPose) -> Frames {
        Frames::of(&self.toy.doll.pattern, pose, self.look)
    }

    pub(super) fn places(&self, all: &[Own], pose: &PlushRigPose) -> Vec<Vec3> {
        let (rest, now) = (&self.toy.doll.rest, self.frames(pose));
        let at = |own: &Own| {
            let pulls = own.parts.iter();
            let moved = pulls.map(|(pull, ride)| match ride {
                Ride::Own(part) => pull.moved(&now.moved(rest, *part)),
                Ride::With(part, by) | Ride::Hung(part, by) => {
                    pull.moved(&(now.moved(rest, *part) * *by))
                }
            });
            moved.sum()
        };
        all.iter().map(at).collect()
    }

    pub(super) fn own(&self, all: &[&Contact], pose: &PlushRigPose) -> Vec<Own> {
        let mut pulls = all.iter().flat_map(|contact| &contact.pulls);
        let rides = pulls.any(|pull| Part::of(pull.joint).is_none());
        let palette = if rides {
            self.toy.palette(pose, self.look)
        } else {
            Vec::new()
        };
        let (rest, now) = (&self.toy.doll.rest, self.frames(pose));
        let ride = |slot: usize| {
            Part::of(slot).map_or_else(
                || {
                    let on = carrier(slot);
                    let own = palette.get(slot).copied().unwrap_or(Mat4::IDENTITY);
                    let by = now.moved(rest, on).inverse() * own;
                    if self.hangs(slot) {
                        Ride::Hung(on, by)
                    } else {
                        Ride::With(on, by)
                    }
                },
                Ride::Own,
            )
        };
        let own = |contact: &&Contact| Own {
            parts: contact
                .pulls
                .iter()
                .map(|pull| (*pull, ride(pull.joint)))
                .collect(),
        };
        all.iter().map(own).collect()
    }

    pub(super) fn at(&self, asked: &[Asked], pose: &PlushRigPose) -> Vec<Vec3> {
        let contacts: Vec<&Contact> = asked.iter().map(|own| own.contact).collect();
        self.places(&self.own(&contacts, pose), pose)
    }

    pub(super) fn whole(
        &self,
        base: &PlushRigPose,
        asked: &[Asked],
        beside: Option<&Dials>,
    ) -> (Dials, PlushRigPose) {
        let bend = self.bend(base, asked);
        let pulled = asked.iter();
        let pulled = pulled.map(|own| Pulled::new(own.to, 1.0, self.toy.arm()));
        let around = Around {
            bend: &bend,
            middle: [0.0; DIALS],
            range: bend.range,
            pulled: pulled.collect(),
        };
        let by = beside.map_or_else(
            || self.settled(&around, asked, &bend.start(), How::Whole),
            |by| self.settled(&around, asked, by, How::Beside),
        );
        (by, bend.pose(&by))
    }

    pub(super) fn bend<'b>(&'b self, base: &'b PlushRigPose, asked: &[Asked]) -> Bend<'b> {
        let held = asked.iter().fold([1.0_f32; 2], |[left, right], own| {
            let [on_left, on_right] = own.contact.on_legs().map(|on| 1.0 - own.amount * on);
            [left.min(on_left), right.min(on_right)]
        });
        Bend::new(base, &self.toy.doll.tape.shape, self.toy.soles, held)
    }

    pub(super) fn settled(
        &self,
        around: &Around,
        asked: &[Asked],
        start: &Dials,
        how: How,
    ) -> Dials {
        let contacts: Vec<&Contact> = asked.iter().map(|own| own.contact).collect();
        let all = self.own(&contacts, around.bend.base);
        let settling = Settling {
            pulled: &around.pulled,
            range: &around.range,
            free: around.bend.free(),
            at: |by: &Dials| self.places(&all, &around.pose(by)),
        };
        let mut pulls = contacts.iter().flat_map(|own| &own.pulls);
        let hangs = pulls.any(|pull| self.hangs(pull.joint));
        match how {
            How::Whole if hangs => self.hung(around, &contacts, &settling.from(start), true),
            How::Beside if hangs => {
                let start = settling.beside(start, FIRM);
                self.hung(around, &contacts, &start, true)
            }
            How::Eased | How::Along if hangs => self.hung(around, &contacts, start, false),
            How::Whole => settling.met(start),
            How::Beside => settling.closer(start),
            How::Eased => settling.from(start),
            How::Along => settling.beside(start, ALONG),
        }
    }

    fn hung(&self, around: &Around, contacts: &[&Contact], start: &Dials, whole: bool) -> Dials {
        let bend = around.bend;
        let mut firm = self.own(contacts, bend.base);
        for own in &mut firm {
            own.parts
                .retain(|(_, ride)| !matches!(ride, Ride::Hung(..)));
        }
        let alone = firm.iter().all(|own| own.parts.is_empty());
        let rigid = |by: &Dials| {
            if alone {
                vec![Vec3::ZERO; firm.len()]
            } else {
                self.places(&firm, &around.pose(by))
            }
        };
        let hung = |by: &Dials| {
            let palette = self.toy.palette(&around.pose(by), self.look);
            let at = |own: &&Contact| {
                let hung = own.pulls.iter().filter(|pull| self.hangs(pull.joint));
                let at = hung.filter_map(|pull| Some(pull.moved(palette.get(pull.joint)?)));
                at.sum()
            };
            contacts.iter().map(at).collect()
        };
        let dials = [bend.free(), bend.under()];
        let pulled = &around.pulled;
        let search = Search::new(&around.range, [&rigid, &hung], (start, pulled), dials);
        if whole {
            search.from(start, pulled)
        } else {
            search.eased(start, pulled)
        }
    }

    fn hangs(&self, slot: usize) -> bool {
        !self.toy.drapes.is_empty() && Part::of(slot).is_none() && !on_face(slot)
    }
}

fn on_face(slot: usize) -> bool {
    (BODY..BODY + FACE).contains(&slot)
}

fn carrier(slot: usize) -> Part {
    Part::Bone(
        if on_face(slot) {
            Bone::Head
        } else {
            Bone::Hips
        },
        false,
    )
}
