use super::foot::Footing;
use super::{Ground, GroundPoint, PI, SIDES, Walker, forward};
use crate::math::{V3, add, sub};
use crate::rig::PlushRigPose;

const TILT: f32 = PI / 6.0;

struct Leg {
    hip: V3,
    aim: V3,
    angles: [f32; 3],
}

impl Walker {
    pub(super) fn stand(
        &self,
        pose: &mut PlushRigPose,
        footings: &[Footing],
        ground: &dyn Ground,
    ) -> f32 {
        let base = footings.iter().map(|f| f.ground).sum::<f32>() / 2.0;
        let (legs, drop) = self.aimed(pose.y, base, footings);
        if let ([left, right], [fl, fr]) = (legs.as_slice(), footings) {
            let [l, r] = [left, right].map(|leg| leg.angles.map(f32::to_degrees));
            (pose.leg_l, pose.knee_l) = ([l[0], l[1]], l[2]);
            (pose.leg_r, pose.knee_r) = ([r[0], r[1]], r[2]);
            pose.ankle_l = tilt(fl.slope, self.heading).to_degrees();
            pose.ankle_r = tilt(fr.slope, self.heading).to_degrees();
        }
        let height = base - drop;
        let raise = legs
            .iter()
            .zip(footings)
            .map(|(leg, footing)| self.sunk(leg, footing, height, ground))
            .fold(0.0, f32::max);
        height + raise.min(drop)
    }

    fn aimed(&self, y: f32, base: f32, footings: &[Footing]) -> (Vec<Leg>, f32) {
        let (sin, cos) = self.heading.sin_cos();
        let rest = self.legs.ankle_rest_height();
        let aims: Vec<(V3, V3)> = SIDES
            .iter()
            .zip(footings)
            .map(|(s, f)| {
                let dx = f.point[0] - self.at[0];
                let dz = f.point[2] - self.at[1];
                let hip = [s * self.legs.hip[0], y + self.legs.hip[1], self.legs.hip[2]];
                let ankle = [
                    dx * cos - dz * sin,
                    f.point[1] + rest - base,
                    dx * sin + dz * cos,
                ];
                (hip, ankle)
            })
            .collect();
        let drop = aims
            .iter()
            .zip(footings)
            .filter(|(_, f)| f.planted)
            .map(|((hip, ankle), _)| self.legs.drop(*hip, *ankle))
            .fold(0.0, f32::max);
        let legs = aims
            .into_iter()
            .map(|(hip, ankle)| {
                let aim = sub(add(ankle, [0.0, drop, 0.0]), hip);
                Leg {
                    hip,
                    aim,
                    angles: self.legs.solve(aim),
                }
            })
            .collect();
        (legs, drop)
    }

    fn sunk(&self, leg: &Leg, footing: &Footing, height: f32, ground: &dyn Ground) -> f32 {
        let end = self.legs.end(leg.angles);
        let ankle = add(leg.hip, end);
        let (sin, cos) = self.heading.sin_cos();
        let x = self.at[0] + ankle[0] * cos + ankle[2] * sin;
        let z = self.at[1] - ankle[0] * sin + ankle[2] * cos;
        let floor = if footing.planted {
            let [px, height, pz] = footing.point;
            let slope = footing.slope;
            GroundPoint { height, slope }.plane([px, pz], [x, z])
        } else {
            ground.at(x, z).height
        };
        let under = floor + self.legs.ankle_rest_height() - (height + ankle[1]);
        let miss = sub(end, leg.aim);
        under.min(miss[1].abs() + miss[0].hypot(miss[2]))
    }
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
