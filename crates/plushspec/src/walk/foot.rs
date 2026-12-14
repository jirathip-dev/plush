use super::{Ground, V3};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Foot {
    pub(super) xz: [f32; 2],
    pub(super) height: Option<f32>,
    pub(super) planted: bool,
    pub(super) from: V3,
    pub(super) to: V3,
    pub(super) start: f32,
}

pub(super) struct Footing {
    pub(super) point: V3,
    pub(super) ground: f32,
    pub(super) slope: [f32; 2],
    pub(super) planted: bool,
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
            self.from = [self.xz[0], self.height.unwrap_or(asked.height), self.xz[1]];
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
            planted: false,
        }
    }

    pub(super) fn plant(&mut self, own: bool, u: f32, ground: &dyn Ground) -> Footing {
        if !self.planted {
            let line = if own {
                lerp(self.from, self.to, self.travelled(u))
            } else {
                self.to
            };
            self.xz = [line[0], line[2]];
            self.planted = true;
        }
        let asked = ground.at(self.xz[0], self.xz[1]);
        self.height = Some(asked.height);
        Footing {
            point: [self.xz[0], asked.height, self.xz[1]],
            ground: asked.height,
            slope: asked.slope,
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

fn lerp(a: V3, b: V3, t: f32) -> V3 {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}
