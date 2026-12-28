use std::cell::RefCell;

use loom_render::{Mat4, Vec3};
use plushspec::PlushRigPose;

use super::bend::legs;
use crate::count::{mix, step};
use plush_loom::{BodyShape, Posture, frame_mat4};

const DIP: f32 = 0.25;
const TURN: f32 = 0.05;
const STAYS: f32 = 5e-5;
const EVEN: f32 = 1e-6;
const AGAIN: usize = 6;
const HALVES: usize = 11;
const SITS: [f32; 2] = [0.10, 0.35];
const FOLDED: [f32; 2] = [0.76, 0.84];
const SETTLES: f32 = 0.01;
const PATH: [f32; 4] = [0.25, 0.5, 0.75, 1.0];

pub(super) type Limits = [[[f32; 2]; 4]; 2];

pub(super) struct Stand<'a> {
    shape: &'a BodyShape,
    own: Posture,
    soles: [Vec3; 2],
    feet: [Mat4; 2],
    still: PlushRigPose,
    leg: f32,
    last: RefCell<(f32, PlushRigPose)>,
}

fn feet(shape: &BodyShape, pose: &PlushRigPose) -> [Mat4; 2] {
    let flat = PlushRigPose {
        view: 0.0,
        ..pose.clone()
    };
    shape
        .rig
        .skeleton(&flat, 0.0, 0.0)
        .shoe
        .map(|own| frame_mat4(&own))
}

impl<'a> Stand<'a> {
    pub(super) fn new(shape: &'a BodyShape, base: &PlushRigPose, soles: [Vec3; 2]) -> Self {
        let own = Posture::standing(shape, base);
        let part = |[_, y, z]: [f32; 3]| y.hypot(z);
        let mut stand = Self {
            shape,
            feet: feet(shape, base),
            soles,
            still: base.clone(),
            leg: part(shape.rig.knee) + part(shape.rig.ankle),
            own,
            last: RefCell::new((0.0, base.clone())),
        };
        stand.still = stand.low(0.0);
        stand.last = RefCell::new((0.0, stand.still.clone()));
        stand
    }

    fn low(&self, by: f32) -> PlushRigPose {
        let mut low = self.own.clone();
        low.pose.y += by;
        for _ in 0..AGAIN {
            let mut far = 0.0_f32;
            let mut pose = low.clone().grounded(self.shape);
            let splay = pose.splay.to_radians();
            let sides = legs(&mut pose).into_iter().zip([-splay, splay]);
            let sides = sides.zip(self.feet.iter().zip(self.soles));
            for (ankle, (([kick, wide, _, pitch], splay), (foot, sole))) in
                low.ankles.iter_mut().zip(sides)
            {
                let turned = Mat4::from_rotation_x(kick.to_radians())
                    * Mat4::from_rotation_z(wide.to_radians())
                    * Mat4::from_rotation_x((*pitch - *kick).to_radians())
                    * Mat4::from_rotation_y(splay);
                let at = foot.transform_point3(sole) - turned.transform_vector3(sole);
                far = far.max(at.distance(ankle.at));
                ankle.at = at;
            }
            if far < EVEN {
                break;
            }
        }
        low.grounded(self.shape)
    }

    fn lowered(&self, by: f32) -> PlushRigPose {
        let mut last = self.last.borrow_mut();
        if last.0.to_bits() != by.to_bits() {
            *last = (by, self.low(by));
        }
        last.1.clone()
    }

    pub(super) fn sink(&self, pose: &mut PlushRigPose, by: f32, limits: &Limits, held: [f32; 2]) {
        let (mut low, mut still, mut base) =
            (self.lowered(by), self.still.clone(), self.own.pose.clone());
        let near = 1.0 - step(0.0, SETTLES * self.leg, by.abs());
        let from = legs(&mut still).into_iter().zip(legs(&mut base));
        let sides = legs(pose).into_iter().zip(legs(&mut low)).zip(from);
        for ((((own, low), (still, base)), limits), held) in sides.zip(limits).zip(held) {
            let [kick, wide, knee, ankle] = own;
            let all = [&mut *kick, wide, &mut *knee].into_iter().zip(low);
            for (((own, low), (still, base)), [least, most]) in
                all.zip(still.into_iter().zip(base)).zip(limits)
            {
                let sunk = (*low - *base + (*base - *still) * near) * held;
                if sunk != 0.0 {
                    *own = (*own + sunk).max(*least).min(*most);
                }
            }
            let ([_, _, _, [least, most]], flat) = (limits, *kick + *knee);
            let bent = *ankle - flat;
            if !(*least..=*most).contains(&bent) {
                *ankle = bent.max(*least).min(*most) + flat;
            }
        }
    }

    fn holds(&self, by: f32, limits: &Limits) -> [bool; 2] {
        let mut sunk = self.own.pose.clone();
        sunk.y += by;
        self.sink(&mut sunk, by, limits, [1.0; 2]);
        let now = feet(self.shape, &sunk);
        let mut feet = now.iter().zip(&self.feet).zip(self.soles);
        [(); 2].map(|()| {
            let Some(((now, was), sole)) = feet.next() else {
                return false;
            };
            let slid = now
                .transform_point3(sole)
                .distance(was.transform_point3(sole));
            let turned = [Vec3::X, Vec3::Z].map(|way| {
                now.transform_vector3(way)
                    .distance(was.transform_vector3(way))
            });
            slid < STAYS && turned.iter().all(|by| *by < TURN)
        })
    }

    fn planted(&self, far: f32, limits: &Limits, held: [f32; 2]) -> f32 {
        if far == 0.0 {
            return far;
        }
        let near = (SETTLES * self.leg).min(far.abs()).copysign(far);
        let path = PATH.map(|part| near * part).into_iter();
        let path = path.chain(PATH.map(|part| mix(near, far, part)));
        let path: Vec<(f32, [bool; 2])> = path.map(|by| (by, self.holds(by, limits))).collect();
        let most = |pick: fn([bool; 2]) -> bool| {
            let mut safe = 0.0;
            for (by, held) in &path {
                if pick(*held) {
                    safe = *by;
                    continue;
                }
                let mut part = by - safe;
                for _ in 0..HALVES {
                    part *= 0.5;
                    if pick(self.holds(safe + part, limits)) {
                        safe += part;
                    }
                }
                break;
            }
            safe
        };
        let own = [most(|[left, _]| left), most(|[_, right]| right)];
        let shares = own.into_iter().zip(held);
        let shares = shares.map(|(own, held)| mix(1.0, own / far, held));
        far * shares.fold(1.0, f32::min)
    }

    pub(super) fn dip(&self, limits: Limits, held: [f32; 2]) -> [f32; 2] {
        if self.own.pose.lie.0 {
            return [0.0; 2];
        }
        let rig = &self.shape.rig;
        let leg = self.leg;
        if !(leg.is_finite() && leg > 0.0) {
            return [0.0; 2];
        }
        let [wide, high, deep] = rig.hip_joint;
        let mut most = [DIP * leg; 2];
        let (mut ahead, mut tall) = (f32::INFINITY, f32::INFINITY);
        for (ankle, side) in self.own.ankles.iter().zip([-1.0, 1.0]) {
            let hip = Vec3::new(side * wide, high + self.own.pose.y, deep);
            let down = hip - ankle.at;
            let upright = step(0.6, 0.9, down.normalize_or_zero().y);
            let level = down.with_y(0.0).length_squared();
            let rise = (leg * leg - level).max(0.0).sqrt() - down.y;
            most[0] = most[0].min(DIP * leg * upright);
            most[1] = most[1].min(rise.max(0.0) * upright);
            ahead = ahead.min(-down.z - rig.knee[2] - rig.ankle[2]);
            tall = tall.min(down.y);
        }
        let stands = 1.0 - step(SITS[0], SITS[1], ahead / leg);
        let stands = stands * step(FOLDED[0], FOLDED[1], tall / leg);
        let [down, up] = most.map(|most| most * stands);
        [-down, up].map(|far| self.planted(far, &limits, held))
    }
}

#[cfg(test)]
mod tests {
    use super::super::bend::{Bend, DIALS};
    use super::*;
    use crate::pattern::Build;
    use crate::stuff::Fabric;

    const SOLES: [Vec3; 2] = [Vec3::ZERO; 2];

    fn shape() -> BodyShape {
        let pattern = Build::default().pattern(Fabric::VELVET.dyed([0.5; 3]));
        pattern.shape()
    }

    fn far(shape: &BodyShape, one: &PlushRigPose, other: &PlushRigPose) -> f32 {
        let feet = |pose| shape.rig.skeleton(pose, 0.0, 0.0).shoe;
        let all = feet(one).into_iter().zip(feet(other));
        let far = all.map(|(a, b)| Vec3::from(a.origin).distance(Vec3::from(b.origin)));
        far.fold(0.0, f32::max)
    }

    #[test]
    fn held_feet_stay_as_the_hips_sink_and_free_ones_come_along() {
        let (shape, base) = (shape(), PlushRigPose::default());
        let mut low = [0.0; DIALS];
        low[0] = Bend::new(&base, &shape, SOLES, [1.0; 2]).range[0][0];
        let sunk = |held| Bend::new(&base, &shape, SOLES, held).pose(&low);
        let held = sunk([1.0; 2]);
        assert!(base.y - held.y > 0.05, "{} is not low", held.y);
        assert!(held.knee_l > 20.0 && held.knee_r > 20.0);
        assert!(far(&shape, &base, &held) < 1e-4);
        assert!(far(&shape, &base, &sunk([0.0; 2])) > 0.05);
    }

    #[test]
    fn a_toy_that_lies_or_sits_does_not_sink() {
        let shape = shape();
        let mut lies = PlushRigPose::default();
        lies.lie.0 = true;
        let sits = crate::toy::seated(&shape, &PlushRigPose::default(), 0.0);
        for base in [lies, sits] {
            let [low, high] = Bend::new(&base, &shape, SOLES, [1.0; 2]).range[0];
            assert!(low.abs() < 1e-9 && high.abs() < 1e-9, "{low} {high}");
        }
    }
}
