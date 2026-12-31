use super::{V3, wrap};
use crate::math::{add, dot, length, sub};
use crate::rig::{PlushRigSpec, mat_vec, rx, rz};

pub(super) const HIT: f32 = 1e-5;
const SPARE: f32 = 0.01;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Legs {
    pub(super) hip: V3,
    knee: V3,
    ankle: V3,
}

impl Legs {
    pub(super) fn of(rig: &PlushRigSpec) -> Self {
        Self {
            hip: rig.hip_joint,
            knee: rig.knee,
            ankle: rig.ankle,
        }
    }

    pub(super) fn rest(&self, side: f32) -> [f32; 2] {
        [
            side * self.hip[0] + self.knee[0] + self.ankle[0],
            self.hip[2] + self.knee[2] + self.ankle[2],
        ]
    }

    pub(super) fn ankle_rest_height(&self) -> f32 {
        self.hip[1] + self.knee[1] + self.ankle[1]
    }

    pub(super) fn reach(&self) -> f32 {
        length(add(self.knee, self.ankle))
    }

    pub(super) fn spread(&self) -> f32 {
        let [x, y, _] = self.shin(self.fold(self.reach().powi(2)));
        x.hypot(y)
    }

    pub(super) fn room(&self, hip: V3, ankle: V3) -> f32 {
        let across = (ankle[0] - hip[0]).powi(2) + (ankle[2] - hip[2]).powi(2);
        let below = (self.reach().powi(2) - across).max(0.0).sqrt();
        below - (hip[1] - ankle[1])
    }

    pub(super) fn drop(&self, hip: V3, ankle: V3) -> f32 {
        (-self.room(hip, ankle)).max(0.0)
    }

    pub(super) fn least(&self) -> f32 {
        length(self.shin(self.fold(0.0))).hypot(SPARE)
    }

    fn fold(&self, far: f32) -> f32 {
        let [kx, ky, kz] = self.knee;
        let [ax, ay, az] = self.ankle;
        let along = ky * ay + kz * az;
        let across = kz * ay - ky * az;
        let bend = along.hypot(across);
        let want = (far - dot(self.knee, self.knee) - dot(self.ankle, self.ankle)) / 2.0 - kx * ax;
        if bend > 0.0 {
            (across.atan2(along) + (want / bend).clamp(-1.0, 1.0).acos()).max(0.0)
        } else {
            0.0
        }
    }

    fn shin(&self, knee: f32) -> V3 {
        let [kx, ky, kz] = self.knee;
        let [ax, ay, az] = self.ankle;
        let (ks, kc) = knee.sin_cos();
        [kx + ax, ky + ay * kc - az * ks, kz + ay * ks + az * kc]
    }

    pub(super) fn solve(&self, aim: V3) -> [f32; 3] {
        let knee = self.fold(dot(aim, aim));
        let shin = self.shin(knee);
        let side = shin[0].hypot(shin[1]);
        let roll = if side > 0.0 {
            let turn = (aim[0] / side).clamp(-1.0, 1.0).acos();
            let lean = shin[1].atan2(shin[0]);
            let [a, b] = [wrap(-turn - lean), wrap(turn - lean)];
            if a.abs() <= b.abs() { a } else { b }
        } else {
            0.0
        };
        let (rs, rc) = roll.sin_cos();
        let down = rs * shin[0] + rc * shin[1];
        let pitch = wrap(aim[2].atan2(aim[1]) - shin[2].atan2(down));
        [pitch, roll, knee]
    }

    pub(super) fn end(&self, [pitch, roll, knee]: [f32; 3]) -> V3 {
        let shin = add(self.knee, mat_vec(&rx(knee), self.ankle));
        mat_vec(&rx(pitch), mat_vec(&rz(roll), shin))
    }

    pub(super) fn reaches(&self, aim: V3) -> bool {
        self.hits(self.solve(aim), aim)
    }

    pub(super) fn hits(&self, angles: [f32; 3], aim: V3) -> bool {
        length(sub(self.end(angles), aim)) < HIT
    }
}
