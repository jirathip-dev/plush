use loom_render::Vec3;
use plushspec::{PlushRigPose, rig::PlushRigSkeleton};

use crate::Idle;
use crate::articulated::{ArticulatedPart, BodyShape, Look, PartSlot, extent};
use crate::face::part;
use crate::gesture::swing;
use crate::leg::{Ankle, Climb, Detour, legs, lowest_on, rest};

const BEHIND: f32 = 0.2;
const MISS: f32 = 1e-3;
const SLACK: f32 = 1.5e-3;
const HALVES: u8 = 7;
const NEAR: f32 = 4e-3;
const DOWN: f32 = 0.02;
const FOOT_LIFTS: u8 = 6;
const DEEP: f32 = 3e-4;
const BOTH: [bool; 2] = [true; 2];

/// A pose with both ankles held in place; `sink` lowers the body until it rests on the ground.
#[derive(Clone, Debug)]
pub struct Posture {
    pub pose: PlushRigPose,
    pub sink: f32,
    pub ankles: [Ankle; 2],
}

#[derive(Clone, Copy)]
pub(crate) struct Room {
    floor: f32,
    stood: f32,
    over: f32,
}

impl Room {
    pub(crate) fn of(shape: &BodyShape, base: &PlushRigPose) -> Self {
        let parts = shape.articulate(base, &Look::default()).parts;
        let floor = parts.iter().map(lowest_of).fold(0.0, f32::min) - SLACK;
        let thigh = shape.leg.at.length() + shape.leg.size.max_element() * 0.5;
        let over = floor + thigh - shape.rig.hip_joint[1];
        Self {
            floor,
            stood: base.y,
            over,
        }
    }

    fn most(self, planted: bool) -> f32 {
        if planted {
            self.stood
        } else {
            self.stood.max(self.over)
        }
    }
}

impl Posture {
    /// `base` with its feet where they stand.
    #[must_use]
    pub fn standing(shape: &BodyShape, base: &PlushRigPose) -> Self {
        let flat = PlushRigPose {
            view: 0.0,
            ..base.clone()
        };
        let [l, r] = shape.rig.skeleton(&flat, 0.0, 0.0).shoe;
        let ankle = |at: [f32; 3], pitch| Ankle {
            at: Vec3::from(at),
            pitch,
        };
        Self {
            pose: base.clone(),
            sink: 0.0,
            ankles: [ankle(l.origin, base.ankle_l), ankle(r.origin, base.ankle_r)],
        }
    }

    pub(crate) fn toward(&self, to: &Self, [body, feet]: [f32; 2], leg: f32) -> Self {
        let ([al, ar], [bl, br]) = (self.ankles, to.ankles);
        Self {
            pose: swing(&self.pose, &to.pose, body),
            sink: self.sink + (to.sink - self.sink) * body,
            ankles: [al.step(bl, feet, leg), ar.step(br, feet, leg)],
        }
    }

    pub(crate) fn at_rest(mut self, shape: &BodyShape, room: Room, lift: f32) -> Self {
        self.pose.y = self.low(shape, room) + lift;
        self
    }

    pub(crate) fn detours(
        shape: &BodyShape,
        [from, to]: [&Self; 2],
        pace: impl Fn(f32) -> [f32; 2],
    ) -> [Detour; 2] {
        let ([x, y, z], leg) = (shape.rig.hip_joint, shape.leg_length());
        let ([al, ar], [bl, br]) = (from.ankles, to.ankles);
        let past = |a: Ankle, b: Ankle, x: f32| {
            if a.at == b.at {
                return Detour::NONE;
            }
            Detour::of(leg, |t| {
                let [body, feet] = pace(t);
                let up = from.pose.y + (to.pose.y - from.pose.y) * body;
                (feet, a.step(b, feet, leg).at - Vec3::new(x, y + up, z))
            })
        };
        [past(al, bl, -x), past(ar, br, x)]
    }

    /// The pose with its legs bent to reach the held ankles.
    #[must_use]
    pub fn grounded(mut self, shape: &BodyShape) -> PlushRigPose {
        if self.sink != 0.0 {
            let base = self.pose.y;
            self.pose.y = base + (resting_height(shape, &self.pose) - base) * self.sink;
        }
        self.bent(shape)
    }

    pub(crate) fn stands(&self, stood: &Self) -> [bool; 2] {
        let ([l, r], [left, right]) = (self.ankles, stood.ankles);
        [l.at == left.at, r.at == right.at]
    }

    pub(crate) fn lift(
        &self,
        shape: &BodyShape,
        room: Room,
        stands: [bool; 2],
        rises: bool,
    ) -> f32 {
        let low = self.low(shape, room);
        let behind = self.ankles.map(|own| rest(shape).z - own.at.z);
        let held = behind[0].max(behind[1]) / (BEHIND * shape.leg_length());
        let most = room.over.min(room.most(stands == BOTH && !rises));
        let up = (most - low).max(0.0) * part(held);
        let held = self.held(shape, low + up, room, stands);
        self.clear(shape, held, room, stands) - low
    }

    pub(crate) fn climb(&self, shape: &BodyShape, room: Room, stands: [bool; 2]) -> Climb {
        let mut own = self.clone();
        own.pose.y = self.clear(shape, self.pose.y, room, stands);
        let (need, whole) = (own.pose.y - self.pose.y, room.over - self.pose.y);
        let pose = own.stepped(shape, room, stands).0;
        let thighs = [pose.leg_l[0], pose.leg_r[0]];
        Climb {
            need,
            whole,
            thighs,
        }
    }

    pub(crate) fn above(
        mut self,
        shape: &BodyShape,
        room: Room,
        stands: [bool; 2],
    ) -> PlushRigPose {
        self.pose.y = self.held(shape, self.pose.y, room, stands);
        self.stepped(shape, room, stands).0
    }

    fn stepped(mut self, shape: &BodyShape, room: Room, stands: [bool; 2]) -> (PlushRigPose, bool) {
        let ([l, r], [left, right]) = (self.ankles, stands);
        let give = |own: Ankle, stands: bool| if stands { 0.0 } else { own.gives(shape) };
        let gives = [give(l, left), give(r, right)];
        let mut pose = self.clone().bent(shape);
        if stands == BOTH {
            return (pose, true);
        }
        for tries in (0..=FOOT_LIFTS).rev() {
            let bones = shape.rig.skeleton(&pose, 0.0, 0.0);
            let sides = bones.leg.iter().zip(&bones.shoe).zip(gives);
            let (mut deep, mut lifts) = (0.0_f32, 0.0_f32);
            for (ankle, ((leg, shoe), give)) in self.ankles.iter_mut().zip(sides) {
                let leg = room.floor - lowest_on(leg, shape.leg);
                let shoe = room.floor - lowest_on(shoe, shape.foot);
                deep = deep.max(leg + SLACK).max(shoe);
                let up = leg.min(give).max(shoe).max(0.0);
                ankle.at.y += up;
                lifts += up;
            }
            if lifts <= 0.0 || tries == 0 {
                return (pose, deep <= DEEP);
            }
            pose = self.clone().bent(shape);
        }
        (pose, false)
    }

    fn low(&self, shape: &BodyShape, room: Room) -> f32 {
        let (base, rests) = (self.pose.y, resting_height(shape, &self.pose));
        (base + (rests - base) * self.sink).max(rests + room.floor)
    }

    fn clear(&self, shape: &BodyShape, low: f32, room: Room, stands: [bool; 2]) -> f32 {
        let most = room.most(stands == BOTH);
        let clears = |y: f32| {
            let mut own = self.clone();
            own.pose.y = y;
            own.stepped(shape, room, stands).1
        };
        if stands == BOTH || most <= low || clears(low) {
            return low;
        }
        let (mut under, mut up) = (low, NEAR);
        while low + up < most && !clears(low + up) {
            (under, up) = (low + up, 2.0 * up);
        }
        halved(under, most.min(low + up), clears)
    }

    fn held(&self, shape: &BodyShape, low: f32, room: Room, stands: [bool; 2]) -> f32 {
        if stands == [false; 2] {
            return low;
        }
        let holds = |y: f32| self.holds(shape, y, room.floor, stands);
        let (mut under, mut clear) = (room.stood - DOWN, room.stood);
        while clear > low && holds(under) {
            (clear, under) = (under, under - DOWN);
        }
        if clear <= low {
            return low;
        }
        low.max(halved(under, clear, holds))
    }

    fn holds(&self, shape: &BodyShape, y: f32, floor: f32, stands: [bool; 2]) -> bool {
        let bones = self.bones(shape, y);
        let [x, up, z] = shape.rig.hip_joint;
        let sides = bones.leg.iter().zip(&bones.shoe).zip(self.ankles);
        let mut sides = sides.zip([-x, x]).zip(stands).filter(|own| own.1);
        sides.all(|((((leg, shoe), ankle), x), _)| {
            let hip = Vec3::new(x, up + y, z);
            let too_far = hip.y > ankle.at.y && hip.distance(ankle.at) > shape.leg_length() - MISS;
            let held = too_far || Vec3::from(shoe.origin).distance(ankle.at) < MISS;
            held && lowest_on(leg, shape.leg) >= floor && lowest_on(shoe, shape.foot) >= floor
        })
    }

    fn bones(&self, shape: &BodyShape, y: f32) -> PlushRigSkeleton {
        let mut own = self.clone();
        (own.pose.view, own.pose.y) = (0.0, y);
        shape.rig.skeleton(&own.bent(shape), 0.0, 0.0)
    }

    fn bent(mut self, shape: &BodyShape) -> PlushRigPose {
        let [l, r] = self.ankles;
        let (leg, knee, ankle) = legs(shape, &self.pose, l, -1.0, self.pose.knee_l);
        (self.pose.leg_l, self.pose.knee_l, self.pose.ankle_l) = (leg, knee, ankle);
        let (leg, knee, ankle) = legs(shape, &self.pose, r, 1.0, self.pose.knee_r);
        (self.pose.leg_r, self.pose.knee_r, self.pose.ankle_r) = (leg, knee, ankle);
        self.pose
    }
}

fn halved(mut under: f32, mut clear: f32, clears: impl Fn(f32) -> bool) -> f32 {
    for _ in 0..HALVES {
        let half = f32::midpoint(under, clear);
        if clears(half) {
            clear = half;
        } else {
            under = half;
        }
    }
    clear
}

fn lowest_of(part: &ArticulatedPart) -> f32 {
    part.local.w_axis.y - extent(&part.local, part.size, Vec3::Y)
}

fn resting_height(shape: &BodyShape, pose: &PlushRigPose) -> f32 {
    let look = Look {
        idle: Idle {
            breath: 1.0,
            ..Idle::default()
        },
        ..Look::default()
    };
    let raised = PlushRigPose {
        y: 0.0,
        ..pose.clone()
    };
    let hip = shape.rig.hip_joint[1] - shape.leg.size.x * 0.5;
    let frame = shape.articulate(&raised, &look);
    let body = frame
        .parts
        .iter()
        .filter(|part| !matches!(part.slot, PartSlot::Leg | PartSlot::Foot));
    -body.map(lowest_of).fold(hip, f32::min)
}

#[cfg(test)]
mod tests {
    #[cfg(not(target_family = "wasm"))]
    mod property_ground;
}
