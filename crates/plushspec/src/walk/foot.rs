use super::{Ground, V3};
use crate::math::lerp;

const SPARE: f32 = 0.1;
const STANCE: f32 = 2.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Foot {
    pub(super) xz: [f32; 2],
    pub(super) height: Option<f32>,
    pub(super) planted: bool,
    pub(super) from: V3,
    pub(super) to: V3,
    pub(super) start: f32,
    pub(super) lead: f32,
}

pub(super) struct Footing {
    pub(super) point: V3,
    pub(super) ground: f32,
    pub(super) slope: [f32; 2],
    pub(super) from: V3,
    pub(super) to: V3,
    pub(super) planted: bool,
}

pub(super) struct Tether {
    pub(super) spot: [f32; 2],
    pub(super) forward: [f32; 2],
    pub(super) stride: f32,
    pub(super) hip: [f32; 2],
    pub(super) reach: f32,
    pub(super) spread: f32,
}

impl Tether {
    fn lead(&self, xz: [f32; 2]) -> f32 {
        let [fx, fz] = self.forward;
        (xz[0] - self.spot[0]) * fx + (xz[1] - self.spot[1]) * fz
    }

    fn hold(&self, xz: [f32; 2], lead: f32) -> [f32; 2] {
        let far = lead.abs().min(STANCE * self.stride).max(self.stride);
        let slack = SPARE.mul_add(self.stride, far).max(0.0);
        let [x, z] = within(self.hip, self.reach, within(self.spot, slack, xz));
        let ([hx, hz], [fx, fz]) = (self.hip, self.forward);
        let aside = (x - hx) * fz - (z - hz) * fx;
        let over = aside - aside.clamp(-self.spread, self.spread);
        [x - over * fz, z + over * fx]
    }
}

fn within(centre: [f32; 2], radius: f32, xz: [f32; 2]) -> [f32; 2] {
    let [cx, cz] = centre;
    let (dx, dz) = (xz[0] - cx, xz[1] - cz);
    let far = dx.hypot(dz);
    if far > radius {
        let kept = radius / far;
        [cx + dx * kept, cz + dz * kept]
    } else {
        xz
    }
}

impl Foot {
    pub(super) fn lift(
        &mut self,
        land: [f32; 2],
        u: f32,
        lift: f32,
        ground: &dyn Ground,
    ) -> Footing {
        let asked = ground.at(land[0], land[1]);
        if self.planted {
            let [x, z] = self.xz;
            let height = self.height.unwrap_or_else(|| asked.plane(land, self.xz));
            self.from = [x, height, z];
            self.start = u;
            self.planted = false;
        }
        self.to = [land[0], asked.height, land[1]];
        let line = lerp(self.from, self.to, self.travelled(u));
        self.xz = [line[0], line[2]];
        self.height = Some(line[1]);
        Footing {
            point: [line[0], line[1] + lift, line[2]],
            ground: line[1],
            slope: asked.slope,
            from: self.from,
            to: self.to,
            planted: false,
        }
    }

    pub(super) fn plant(
        &mut self,
        own: bool,
        u: f32,
        tether: &Tether,
        ground: &dyn Ground,
    ) -> Footing {
        if !self.planted {
            let line = if own {
                lerp(self.from, self.to, self.travelled(u))
            } else {
                self.to
            };
            self.xz = [line[0], line[2]];
            self.lead = tether.lead(self.xz);
            self.planted = true;
        }
        self.xz = tether.hold(self.xz, self.lead);
        let asked = ground.at(self.xz[0], self.xz[1]);
        self.height = Some(asked.height);
        let point = [self.xz[0], asked.height, self.xz[1]];
        Footing {
            point,
            ground: asked.height,
            slope: asked.slope,
            from: point,
            to: point,
            planted: true,
        }
    }
}

impl Foot {
    fn travelled(&self, u: f32) -> f32 {
        if self.start < 1.0 {
            ((u - self.start) / (1.0 - self.start)).clamp(0.0, 1.0)
        } else {
            1.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod property_foot;
}
