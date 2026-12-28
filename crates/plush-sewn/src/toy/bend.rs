use loom_render::Vec3;
use plushspec::PlushRigPose;

use super::stand::{Limits, Stand};
use crate::count::finite;
use plush_loom::BodyShape;

pub(super) const DIALS: usize = 21;
pub(super) type Dials = [f64; DIALS];

const ELBOWS: [usize; 2] = [8, 15];
const KNEES: [usize; 2] = [11, 18];
const LEGS: [usize; 2] = [9, 16];
const FLEX: f32 = 12.0;
const TRUNK: [[f32; 2]; 6] = [
    [0.0, 0.0],
    [-20.0, 45.0],
    [-20.0, 20.0],
    [-32.0, 32.0],
    [-60.0, 60.0],
    [-30.0, 30.0],
];
const LIMB: [[f32; 2]; 7] = [
    [-180.0, 60.0],
    [-35.0, 120.0],
    [0.0, 140.0],
    [-110.0, 45.0],
    [-15.0, 55.0],
    [0.0, 130.0],
    ANKLE,
];
const ANKLE: [f32; 2] = [-50.0, 50.0];
const TAIL: [f32; 2] = [-50.0, 50.0];
const BODY_COST: f32 = 2.5;
const DIP_COST: f32 = 3.0;

pub(super) struct Bend<'a> {
    pub(super) base: &'a PlushRigPose,
    stand: Stand<'a>,
    held: [f32; 2],
    unit: [f32; DIALS],
    limits: [[f32; 2]; DIALS],
    pub(super) range: [[f64; 2]; DIALS],
}

pub(super) fn narrow(of: f64) -> f32 {
    Vec3::ZERO.as_dvec3().with_x(of).as_vec3().x
}

fn dials(pose: &mut PlushRigPose) -> [&mut f32; DIALS] {
    let PlushRigPose {
        y,
        lean,
        roll,
        head: [nod, turn, tilt],
        arm_l: [swing_l, out_l],
        elbow_l,
        leg_l: [kick_l, wide_l],
        knee_l,
        ankle_l,
        arm_r: [swing_r, out_r],
        elbow_r,
        leg_r: [kick_r, wide_r],
        knee_r,
        ankle_r,
        tail,
        ..
    } = pose;
    [
        y, lean, roll, nod, turn, tilt, swing_l, out_l, elbow_l, kick_l, wide_l, knee_l, ankle_l,
        swing_r, out_r, elbow_r, kick_r, wide_r, knee_r, ankle_r, tail,
    ]
}

pub(super) fn legs(pose: &mut PlushRigPose) -> [[&mut f32; 4]; 2] {
    let ([kick_l, wide_l], [kick_r, wide_r]) = (&mut pose.leg_l, &mut pose.leg_r);
    [
        [kick_l, wide_l, &mut pose.knee_l, &mut pose.ankle_l],
        [kick_r, wide_r, &mut pose.knee_r, &mut pose.ankle_r],
    ]
}

fn turn(dial: &mut f32, by: f32) {
    if by != 0.0 {
        *dial += by;
    }
}

fn leg_limits(all: &[[f32; 2]; DIALS]) -> Limits {
    LEGS.map(|first| {
        let mut leg = all.iter().skip(first);
        [(); 4].map(|()| leg.next().copied().unwrap_or_default())
    })
}

fn mirrored([low, high]: [f32; 2]) -> [f32; 2] {
    [-high, -low]
}

impl<'a> Bend<'a> {
    pub(super) fn new(
        base: &'a PlushRigPose,
        shape: &'a BodyShape,
        soles: [Vec3; 2],
        held: [f32; 2],
    ) -> Self {
        let stand = Stand::new(shape, base, soles);
        let rig = &shape.rig;
        let (thigh, shin) = (Vec3::from(rig.knee), Vec3::from(rig.ankle));
        let along = thigh.y * shin.y + thigh.z * shin.z;
        let straight = (thigh.z * shin.y - thigh.y * shin.z).atan2(along);
        let mut right = LIMB;
        right[5][0] = finite(straight.to_degrees(), 0.0);
        let mut left = right;
        (left[1], left[4]) = (mirrored(right[1]), mirrored(right[4]));
        let sides = left.into_iter().chain(right).chain([TAIL]);
        let mut all = TRUNK.into_iter().chain(sides);
        let mut limits = std::array::from_fn(|_| all.next().unwrap_or_default());
        let long = thigh.length() + shin.length();
        let mut unit = [1.0_f32.to_degrees(); DIALS];
        if !(long.is_finite() && long > 0.0) {
            for first in LEGS {
                unit.iter_mut()
                    .skip(first)
                    .take(4)
                    .for_each(|own| *own = f32::NAN);
            }
        }
        unit[0] = long / DIP_COST;
        (unit[1], unit[2]) = (unit[1] / BODY_COST, unit[2] / BODY_COST);
        let mut now = base.clone();
        for [kick, _, knee, ankle] in legs(&mut now) {
            *ankle -= *kick + *knee;
        }
        let now = dials(&mut now).map(|own| *own);
        for ([low, high], own) in limits.iter_mut().zip(now) {
            (*low, *high) = (low.min(own), high.max(own));
        }
        limits[0] = stand.dip(leg_limits(&limits), held).map(|by| base.y + by);
        let mut range = [[0.0; 2]; DIALS];
        let own = limits.iter().zip(now);
        for ((range, unit), (limit, own)) in range.iter_mut().zip(&mut unit).zip(own) {
            let ends = limit.map(|limit| f64::from((limit - own) / *unit));
            if unit.is_finite() && ends.iter().all(|end| end.is_finite()) {
                *range = ends;
            } else {
                *unit = 0.0;
            }
        }
        Self {
            base,
            stand,
            held,
            unit,
            limits,
            range,
        }
    }

    pub(super) fn free(&self) -> [bool; DIALS] {
        std::array::from_fn(|dial| match dial {
            9..=12 => self.held[0] < 1.0,
            16..=19 => self.held[1] < 1.0,
            _ => true,
        })
    }

    pub(super) fn under(&self) -> [bool; DIALS] {
        let mut under = self.free();
        for (dial, under) in under.iter_mut().enumerate() {
            *under &= matches!(dial, 0..=2 | 9..=12 | 16..=20);
        }
        under
    }

    pub(super) fn start(&self) -> Dials {
        let mut start = [0.0; DIALS];
        for (i, ((own, [_, high]), unit)) in
            start.iter_mut().zip(self.range).zip(self.unit).enumerate()
        {
            if ELBOWS.contains(&i) || KNEES.contains(&i) {
                *own = (f64::from(FLEX) / f64::from(unit)).min(high);
            }
        }
        start
    }

    pub(super) fn pose(&self, by: &Dials) -> PlushRigPose {
        let mut pose = self.base.clone();
        let own = dials(&mut pose).into_iter().zip(by).zip(self.unit);
        for ((dial, by), unit) in own {
            turn(dial, narrow(by * f64::from(unit)));
        }
        let mut was = self.base.clone();
        let was = legs(&mut was).map(|[kick, _, knee, _]| *kick + *knee);
        for ([kick, _, knee, ankle], was) in legs(&mut pose).into_iter().zip(was) {
            turn(ankle, finite(*kick + *knee - was, 0.0));
        }
        let sunk = pose.y - self.base.y;
        if sunk != 0.0 {
            let limits = leg_limits(&self.limits);
            self.stand.sink(&mut pose, sunk, &limits, self.held);
        }
        pose
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pattern::Build;
    use crate::stuff::Fabric;

    const SOLES: [Vec3; 2] = [Vec3::ZERO; 2];

    fn shape() -> BodyShape {
        let pattern = Build::default().pattern(Fabric::VELVET.dyed([0.5; 3]));
        pattern.shape()
    }

    #[test]
    fn no_bend_is_the_authors_own_pose() {
        let base = PlushRigPose {
            view: 12.0,
            lean: 4.0,
            knee_l: 20.0,
            ankle_r: 7.0,
            ..PlushRigPose::default()
        };
        let own = Bend::new(&base, &shape(), SOLES, [1.0; 2]).pose(&[0.0; DIALS]);
        assert_eq!(own, base);
    }

    #[test]
    fn joints_end_at_their_limits_or_where_the_author_put_them() {
        let shape = shape();
        let (tame, wild) = (
            PlushRigPose::default(),
            PlushRigPose {
                elbow_r: -30.0,
                lean: 70.0,
                ..PlushRigPose::default()
            },
        );
        let ends = |base: &PlushRigPose, end: usize| {
            let bend = Bend::new(base, &shape, SOLES, [1.0; 2]);
            let end = |range: [f64; 2]| range.get(end).copied().unwrap_or(f64::NAN);
            bend.pose(&bend.range.map(end))
        };
        let near = |one: f32, other: f32| assert!((one - other).abs() < 1e-3, "{one} {other}");
        let (low, high) = (ends(&tame, 0), ends(&tame, 1));
        near(low.elbow_r, 0.0);
        near(high.elbow_r, 140.0);
        near(low.arm_l[1], -120.0);
        near(high.arm_r[1], 120.0);
        near(ends(&wild, 0).elbow_r, -30.0);
        near(ends(&wild, 1).lean, 70.0);
    }

    #[test]
    fn a_dial_without_a_sound_range_stays_as_it_is() {
        let base = PlushRigPose {
            tail: f32::NAN,
            knee_l: f32::INFINITY,
            ..PlushRigPose::default()
        };
        let own = PlushRigPose::default();
        let legs = [0, 9, 10, 11, 12, 16, 17, 18, 19];
        let mut all = vec![(shape(), base, vec![11, 20])];
        for bones in [0.0, f32::NAN, f32::INFINITY] {
            let mut stumps = shape();
            (stumps.rig.knee, stumps.rig.ankle) = ([bones; 3], [bones; 3]);
            all.push((stumps, own.clone(), legs.to_vec()));
        }
        for (shape, base, broken) in all {
            let bend = Bend::new(&base, &shape, SOLES, [1.0; 2]);
            for (dial, [low, high]) in bend.range.into_iter().enumerate() {
                assert!(low <= 0.0 && high >= 0.0, "{dial}: {low} {high}");
                assert!(!broken.contains(&dial) || high - low < 1e-9, "{dial} moves");
            }
            let pose = bend.pose(&bend.range.map(|[low, _]| low));
            assert_eq!(pose.y.to_bits(), base.y.to_bits());
            assert_eq!(pose.tail.is_nan(), base.tail.is_nan());
            assert!(pose.arm_r[0].is_finite() && pose.lean < -10.0);
        }
    }
}
