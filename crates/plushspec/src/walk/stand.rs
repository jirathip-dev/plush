use super::foot::Footing;
use super::posed::mean;
use super::{Ground, GroundPoint, PI, SIDES, Walker, forward};
use crate::math::{V3, add, sub};
use crate::rig::PlushRigPose;

const TILT: f32 = PI / 6.0;
const STEP: f32 = 1e-4;
const HALVINGS: usize = 12;

struct Leg {
    hip: V3,
    angles: [f32; 3],
    stands: bool,
}

struct Heights {
    figure: f32,
    drop: f32,
    top: f32,
}

impl Walker {
    pub(super) fn stand(
        &self,
        pose: &mut PlushRigPose,
        footings: &[Footing],
        ground: &dyn Ground,
    ) -> f32 {
        let base = mean(footings) + self.lag;
        let top = footings.iter().map(|f| f.ground).fold(base, f32::max);
        let ankles = self.ankles(pose.y, base, footings);
        let drop = self.drop(&ankles, footings);
        let down = if drop > 0.0 {
            drop
        } else {
            -self.rise(&ankles, footings)
        };
        let mut legs = self.aimed(&ankles, footings, down);
        let figure = base - down;
        let raise = self.clear(&mut legs, footings, &Heights { figure, drop, top }, ground);
        if let ([left, right], [fl, fr]) = (legs.as_slice(), footings) {
            let [l, r] = [left, right].map(|leg| leg.angles.map(f32::to_degrees));
            (pose.leg_l, pose.knee_l) = ([l[0], l[1]], l[2]);
            (pose.leg_r, pose.knee_r) = ([r[0], r[1]], r[2]);
            pose.ankle_l = tilt(fl.slope, self.heading).to_degrees();
            pose.ankle_r = tilt(fr.slope, self.heading).to_degrees();
        }
        figure + raise
    }

    fn ankles(&self, y: f32, base: f32, footings: &[Footing]) -> Vec<(V3, V3)> {
        let (sin, cos) = self.heading.sin_cos();
        let rest = self.legs.ankle_rest_height();
        let own = SIDES.iter().zip(footings).map(|(s, f)| {
            let dx = f.point[0] - self.at[0];
            let dz = f.point[2] - self.at[1];
            let hip = [s * self.legs.hip[0], y + self.legs.hip[1], self.legs.hip[2]];
            let ankle = [
                dx * cos - dz * sin,
                f.point[1] + rest - base,
                dx * sin + dz * cos,
            ];
            (hip, ankle)
        });
        own.collect()
    }

    fn drop(&self, ankles: &[(V3, V3)], footings: &[Footing]) -> f32 {
        let planted = ankles.iter().zip(footings).filter(|(_, f)| f.planted);
        planted
            .map(|((hip, ankle), _)| self.legs.drop(*hip, *ankle))
            .fold(0.0, f32::max)
    }

    fn rise(&self, ankles: &[(V3, V3)], footings: &[Footing]) -> f32 {
        let planted = ankles.iter().zip(footings).filter(|(_, f)| f.planted);
        planted
            .map(|((hip, ankle), _)| {
                let across = (ankle[0] - hip[0]).hypot(ankle[2] - hip[2]);
                let (over, fold) = (hip[1] - ankle[1], self.folded(across));
                let is_above = (over + fold).is_sign_negative();
                if is_above { 0.0 } else { fold - over }
            })
            .fold(0.0, f32::max)
    }

    pub(super) fn folded(&self, across: f32) -> f32 {
        (self.least.powi(2) - across.powi(2)).max(0.0).sqrt()
    }

    fn aimed(&self, ankles: &[(V3, V3)], footings: &[Footing], down: f32) -> Vec<Leg> {
        let own = ankles.iter().zip(footings).map(|((hip, ankle), footing)| {
            let aim = sub(add(*ankle, [0.0, down, 0.0]), *hip);
            let solved = self.legs.solve(aim);
            Leg {
                hip: *hip,
                angles: solved,
                stands: footing.planted && self.legs.hits(solved, aim),
            }
        });
        own.collect()
    }

    fn clear(
        &self,
        legs: &mut [Leg],
        footings: &[Footing],
        heights: &Heights,
        ground: &dyn Ground,
    ) -> f32 {
        let mut raise = if legs.iter().any(|leg| leg.stands) {
            0.0
        } else {
            f32::NEG_INFINITY
        };
        for leg in legs.iter_mut().filter(|leg| !leg.stands) {
            raise = raise.max(self.sunk(leg, footings, heights, ground));
        }
        raise
    }

    fn sunk(
        &self,
        leg: &mut Leg,
        footings: &[Footing],
        heights: &Heights,
        ground: &dyn Ground,
    ) -> f32 {
        let end = self.legs.end(leg.angles);
        let ankle = add(leg.hip, end);
        let spot = self.beside([ankle[0], ankle[2]]);
        let floor = ground.at(spot[0], spot[1]).height;
        let uneven = footings.iter().any(|f| f.is_uneven(spot, floor));
        let under = floor + self.legs.ankle_rest_height() - (heights.figure + ankle[1]);
        let most = heights.drop.max(heights.top.max(floor) - heights.figure);
        let want = if uneven { under } else { under - most };
        let bend = if (STEP - want).is_sign_negative() {
            self.bend(end, want)
        } else {
            0.0
        };
        if bend <= STEP {
            return under;
        }
        leg.angles = self.legs.solve(raised(end, bend));
        under - bend
    }

    fn bend(&self, end: V3, want: f32) -> f32 {
        let reaches = |bend: f32| self.legs.reaches(raised(end, bend));
        if reaches(want) {
            return want;
        }
        let halve = |(low, high): (f32, f32), _| {
            let mid = f32::midpoint(low, high);
            if reaches(mid) {
                (mid, high)
            } else {
                (low, mid)
            }
        };
        (0..HALVINGS).fold((0.0, want), halve).0
    }
}

impl Footing {
    fn is_uneven(&self, spot: [f32; 2], floor: f32) -> bool {
        let [x, y, z] = self.from;
        [(spot, floor), ([x, z], y)]
            .into_iter()
            .any(|(at, height)| (height - self.plane(at)).abs() > STEP)
    }

    fn plane(&self, spot: [f32; 2]) -> f32 {
        let ([x, height, z], slope) = (self.to, self.slope);
        GroundPoint { height, slope }.plane([x, z], spot)
    }
}

fn raised(end: V3, bend: f32) -> V3 {
    add(end, [0.0, bend, 0.0])
}

fn tilt(slope: [f32; 2], heading: f32) -> f32 {
    let [fx, fz] = forward(heading);
    (-slope[0].mul_add(fx, slope[1] * fz).atan()).clamp(-TILT, TILT)
}

#[cfg(test)]
mod tests {
    use super::*;

    mod property_stand;
}
