use loom_render::{Vec2, Vec3};

use crate::count::float;
use crate::face::mask::{Anchor, COLUMNS};
use crate::pattern::MouthMark;

pub(super) const DROPS: usize = 9;
const WIDEST: f32 = 1.3;
const ROUNDEST: f32 = 0.55;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Lips {
    pub(crate) curve: Vec<Anchor>,
    pub(crate) cleft: Vec<Anchor>,
    pub(super) drops: [[Vec3; DROPS]; COLUMNS],
    pub(super) lift: f32,
}

pub(super) fn lips(
    mouth: &MouthMark,
    curve: Vec<Anchor>,
    cleft: Vec<Anchor>,
    find: &impl Fn(Vec2) -> Anchor,
) -> Lips {
    let columns: Vec<f32> = lip_columns().collect();
    let open = mouth.open.min(mouth.width * ROUNDEST);
    let drops = std::array::from_fn(|column| {
        let u = columns.get(column).copied().unwrap_or(0.0);
        let top = mouth.at + Vec2::new(u * mouth.width * 0.5, mouth.smile * u * u);
        let mut last = f32::MIN;
        std::array::from_fn(|i| {
            let down = open * WIDEST * float(i) / float(DROPS - 1);
            let place = find(top - Vec2::Y * down);
            let at = place.at + place.out * (mouth.thread * (0.5 + 0.6 * float(i.min(3))));
            let held = at.z.max(last - 1.4 * open * WIDEST / float(DROPS - 1));
            last = held;
            at.with_z(held)
        })
    });
    Lips {
        curve,
        cleft,
        drops,
        lift: mouth.width * 0.11,
    }
}

pub(crate) fn lip_columns() -> impl Iterator<Item = f32> {
    (0..COLUMNS).map(|i| (float(i) - 2.0) * 0.4)
}

pub(super) fn parting(u: f32) -> f32 {
    (1.0 - u.powi(4)).max(0.0).sqrt()
}

impl Lips {
    pub(super) fn drop(&self, column: usize, far: f32) -> Vec3 {
        let Some(path) = self.drops.get(column) else {
            return Vec3::ZERO;
        };
        let on = far.clamp(0.0, WIDEST) / WIDEST * float(DROPS - 1);
        let low = crate::count::whole(on, DROPS - 2);
        let at = |i: usize| path.get(i).copied().unwrap_or_default();
        at(low).lerp(at(low + 1), on - float(low)) - at(0)
    }
}
