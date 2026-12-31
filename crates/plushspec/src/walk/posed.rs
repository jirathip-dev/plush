use super::foot::{Foot, Footing};
use super::{Ground, Walker};

const LEVEL: f32 = 0.5;

impl Walker {
    pub(super) fn as_posed(&mut self, y: f32, ground: &dyn Ground) -> f32 {
        let under = ground.at(self.at[0], self.at[1]);
        let hip = under.height + y + self.legs.hip[1] - self.legs.ankle_rest_height();
        let [x, z] = self.legs.rest(0.0);
        let own = z - self.legs.hip[2];
        let folds = |height: f32| hip - height >= self.folded(x.hypot(own));
        let ways = if self.left_stands() {
            [(-1.0, 1.0), (1.0, -1.0)]
        } else {
            [(-1.0, -1.0), (1.0, 1.0)]
        };
        let feet = ways.map(|(side, way)| {
            let out = way * self.folded(x) - own;
            let lead = |height: f32| if folds(height) { 0.0 } else { out };
            let near = lead(under.plane(self.at, self.spot(side, 0.0)));
            let [x, z] = self.spot(side, near);
            let height = ground.at(x, z).height;
            let lead = if near == 0.0 { lead(height) } else { near };
            (self.spot(side, lead), height, lead)
        });
        for (foot, (xz, height, lead)) in self.feet.iter_mut().zip(feet) {
            *foot = Foot {
                xz,
                height: Some(height),
                planted: true,
                lead,
                ..*foot
            };
        }
        self.slept = Some(under.height);
        under.height
    }

    pub(super) fn level(&mut self, dt: f32, bob: f32, footings: &[Footing]) {
        self.lag = if let Some(height) = self.slept.take() {
            height - mean(footings) - bob
        } else {
            self.lag - self.lag.clamp(-LEVEL * dt, LEVEL * dt)
        };
    }
}

pub(super) fn mean(footings: &[Footing]) -> f32 {
    footings.iter().map(|f| f.ground).sum::<f32>() / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    mod property_posed;
}
