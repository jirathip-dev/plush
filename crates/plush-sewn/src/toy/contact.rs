use loom_render::{Mat4, Vec3};

use super::Surface;
use super::bend::narrow;
use super::limb::Limb;
use crate::count::{finite, slot};
use crate::pattern::Bone;

/// A named place of a toy, to be brought to a place on anything: light to keep, and the same in every pose. Take it from the close surface for a live game too, and both show the same pose.
#[derive(Clone, Debug, PartialEq)]
pub struct Contact {
    pub(super) pulls: Vec<Pull>,
    limb: Limb,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pull {
    pub(super) joint: usize,
    at: Vec3,
    weight: f32,
}

impl Pull {
    pub(super) fn moved(&self, by: &Mat4) -> Vec3 {
        by.transform_vector3(self.at) + by.w_axis.truncate() * self.weight
    }
}

impl Surface {
    /// The place `name` as [`crate::Sewn::finished`] takes it, one of the host's own [`Surface::marked`] too. `None` if the toy has no such part.
    #[must_use]
    pub fn contact(&self, name: impl AsRef<str>) -> Option<Contact> {
        let (spot, limb) = self.owned(name)?;
        let (tris, _) = self.indices.as_chunks::<3>();
        let tri = tris.get(slot(spot.triangle))?;
        let [right, up] = spot.share.map(narrow);
        let shares = [1.0 - right - up, right, up];
        let mut pulls: Vec<Pull> = Vec::new();
        for ((corner, at), share) in tri.iter().zip(self.corners(tri)).zip(shares) {
            let skin = self.skins.get(slot(*corner))?;
            for (joint, weight) in skin.joints.map(usize::from).into_iter().zip(skin.weights) {
                let weight = weight * share;
                if weight == 0.0 {
                    continue;
                }
                match pulls.iter_mut().find(|pull| pull.joint == joint) {
                    Some(pull) => {
                        pull.at += at * weight;
                        pull.weight += weight;
                    }
                    None => pulls.push(Pull {
                        joint,
                        at: at * weight,
                        weight,
                    }),
                }
            }
        }
        Some(Contact { pulls, limb })
    }
}

/// When a place meets another, in seconds of the author's own clock. Before `start` and after `end` the pose is the author's own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct When {
    /// When it begins to leave the author's pose; `f32::NEG_INFINITY` if it is there from the first.
    pub start: f32,
    /// From when on the two places are together.
    pub arrive: f32,
    /// Until when they are.
    pub leave: f32,
    /// When the pose is the author's again; `f32::INFINITY` never to let go.
    pub end: f32,
}

impl When {
    /// Together from `arrive` for `hold` seconds, with `ease` seconds to come there and as many to let go. An `ease` below 0 counts as 0, and with a `hold` below 0, however small, they never meet: `leave` and `end` are then [`f32::NEG_INFINITY`].
    #[must_use]
    pub const fn new(arrive: f32, hold: f32, ease: f32) -> Self {
        let ease = if ease < 0.0 { 0.0 } else { ease };
        let leave = if hold < 0.0 {
            f32::NEG_INFINITY
        } else {
            arrive + hold
        };
        Self {
            start: arrive - ease,
            arrive,
            leave,
            end: leave + ease,
        }
    }

    /// How much the meeting counts at `seconds`: 0 not at all, 1 from `arrive` to `leave`, and eased between. A `start` after `arrive` or an `end` before `leave` eases nothing, and it is still 0 before the one and after the other. A `leave` before `arrive`, as a `hold` below 0 gives, or a time that is not a number makes it 0 throughout.
    #[must_use]
    pub fn amount(&self, seconds: f32) -> f32 {
        if !self.sound() {
            return 0.0;
        }
        let part = |now: f32, from: f32, to: f32| {
            if now >= to.max(from) || now.is_finite() && from == f32::NEG_INFINITY {
                return 1.0;
            }
            if now <= from {
                return 0.0;
            }
            let t = finite((now - from) / (to - from), 0.0).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let comes = part(seconds, self.start, self.arrive);
        comes.min(part(-seconds, -self.end, -self.leave))
    }

    fn sound(&self) -> bool {
        let own = [self.start, self.arrive, self.leave, self.end];
        own.iter().all(|own| !own.is_nan()) && self.leave >= self.arrive
    }

    pub(super) fn span(&self) -> [f32; 2] {
        if self.sound() {
            [self.start, self.end]
        } else {
            [f32::INFINITY, f32::NEG_INFINITY]
        }
    }
}

/// One place of a toy, the point of the world it is to meet, and when.
#[derive(Clone, Debug, PartialEq)]
pub struct Meeting {
    pub contact: Contact,
    /// Where the other place is at this moment. It may move: give each frame's own.
    pub to: Vec3,
    pub when: When,
}

impl Contact {
    pub(super) fn on_legs(&self) -> [f32; 2] {
        [false, true].map(|right| {
            let leg = Limb::of(Bone::Leg, right);
            let own = self.pulls.iter();
            let own = own.filter(|pull| self.limb == leg && leg.has(pull.joint));
            own.map(|pull| pull.weight).sum::<f32>().clamp(0.0, 1.0)
        })
    }

    /// This place at the point `to` of the world, such as the `at` of a posed loom spot.
    #[must_use]
    pub fn meets(&self, to: Vec3, when: When) -> Meeting {
        Meeting {
            contact: self.clone(),
            to,
            when,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_meeting_eases_in_holds_and_eases_out() {
        let when = When::new(2.0, 1.0, 0.5);
        for (seconds, right) in [
            (-9.0, 0.0),
            (1.5, 0.0),
            (1.75, 0.5),
            (2.0, 1.0),
            (3.0, 1.0),
            (3.25, 0.5),
            (3.5, 0.0),
            (99.0, 0.0),
            (f32::NAN, 0.0),
        ] {
            assert!((when.amount(seconds) - right).abs() < 1e-6, "{seconds}");
        }
        let snaps = When::new(2.0, 1.0, 0.0);
        let told = [1.99, 2.0, 3.0, 3.01].map(|seconds| snaps.amount(seconds));
        assert!(
            told.iter()
                .zip([0.0, 1.0, 1.0, 0.0])
                .all(|(a, b)| (a - b).abs() < 1e-6)
        );
        let forever = When {
            leave: f32::INFINITY,
            end: f32::INFINITY,
            ..when
        };
        assert!((forever.amount(1e6) - 1.0).abs() < 1e-6);
        let never_lets_go = When {
            end: f32::INFINITY,
            ..when
        };
        let always_there = When {
            start: f32::NEG_INFINITY,
            ..when
        };
        for (own, seconds, right) in [
            (never_lets_go, 1.5, 0.0),
            (never_lets_go, 1.75, 0.5),
            (never_lets_go, 3.01, 1.0),
            (never_lets_go, 1e6, 1.0),
            (never_lets_go, f32::NAN, 0.0),
            (always_there, -1e6, 1.0),
            (always_there, 3.25, 0.5),
            (always_there, f32::NAN, 0.0),
        ] {
            assert!((own.amount(seconds) - right).abs() < 1e-6, "{seconds}");
        }
    }

    #[test]
    fn a_meeting_that_holds_for_less_than_nothing_never_comes() {
        for (arrive, hold, ease) in [
            (2.0, -1.0, 0.5),
            (2.0, -0.1, 0.5),
            (2.0, -0.1, 0.0),
            (2.0, -1e-3, 9.0),
            (2.0, -f32::MIN_POSITIVE, 0.5),
            (86_400.0, -1e-3, 0.5),
            (f32::NEG_INFINITY, -1.0, 0.5),
        ] {
            let backwards = When::new(arrive, hold, ease);
            let from = if arrive.is_finite() { arrive } else { 0.0 };
            for part in 0..80_u8 {
                let own = backwards.amount(from - 2.0 + f32::from(part) * 0.05);
                assert!(own.abs() < 1e-6, "{hold} never arrives: {own}");
            }
        }
    }

    #[test]
    fn a_meeting_set_the_wrong_way_round_is_off_outside_its_times() {
        let no_ease = When::new(1.0, 1.0, -0.5);
        assert_eq!(no_ease, When::new(1.0, 1.0, 0.0));
        let late = When {
            start: 1.5,
            arrive: 1.0,
            leave: 3.0,
            end: 2.5,
        };
        let over = When { end: 1.2, ..late };
        let broken = When {
            leave: f32::NAN,
            ..late
        };
        for (own, seconds, right) in [
            (no_ease, -100.0, 0.0),
            (no_ease, 0.0, 0.0),
            (no_ease, 1.0, 1.0),
            (no_ease, 2.0, 1.0),
            (no_ease, 2.01, 0.0),
            (no_ease, 100.0, 0.0),
            (late, -100.0, 0.0),
            (late, 1.2, 0.0),
            (late, 1.5, 1.0),
            (late, 2.5, 1.0),
            (late, 2.7, 0.0),
            (late, 100.0, 0.0),
            (over, 1.1, 0.0),
            (over, 1.4, 0.0),
            (over, 2.0, 0.0),
            (broken, 2.0, 0.0),
        ] {
            let told = own.amount(seconds);
            assert!((told - right).abs() < 1e-6, "{own:?}: {told} at {seconds}");
        }
    }
}
