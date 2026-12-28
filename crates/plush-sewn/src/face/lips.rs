use loom_render::{Vec2, Vec3};

use crate::count::{float, mirrored, mix};
use crate::face::mask::{Anchor, COLUMNS};
use crate::pattern::MouthMark;

pub(super) const DROPS: usize = 9;
const WIDEST: f32 = 1.3;
const ROUNDEST: f32 = 0.55;
const MIDWAY: f32 = 0.67;
const STEPS: usize = 8;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Lips {
    pub(crate) curve: Vec<Anchor>,
    pub(crate) cleft: Vec<Anchor>,
    pub(super) drops: [[Vec3; DROPS]; COLUMNS],
    lift: f32,
    ends: [Vec3; 2],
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
    let lift = mouth.width * 0.11;
    let deep = -1.6 * mouth.smile.max(0.0) - 1.4 * lift;
    let ends = [(1.6 * lift, 0.8 * lift), (deep, -lift)].map(|far| stretched(mouth, far, find));
    Lips {
        curve,
        cleft,
        drops,
        lift,
        ends,
    }
}

fn stretched(mouth: &MouthMark, (far, set): (f32, f32), find: &impl Fn(Vec2) -> Anchor) -> Vec3 {
    let on = |u: f32| mouth.at + Vec2::new(u * mouth.width * 0.5, mouth.smile * u * u);
    let (corner, midway) = (on(1.0), on(MIDWAY));
    let (end, middle) = (find(corner).at, find(midway).at);
    let mut tries = (0..STEPS).map(|i| {
        let up = mix(far, set, float(i) / float(STEPS));
        let place = find(corner + Vec2::Y * up);
        place.at + place.out * (mouth.thread * 0.8) - end
    });
    let lies = |by: &Vec3| {
        let part = *by * MIDWAY.powi(3);
        let sunk = find(midway + part.truncate()).at.z - middle.z - part.z;
        sunk < 0.6 * mouth.thread && by.z.abs() < 0.8 * by.y.abs()
    };
    tries.find(lies).unwrap_or(Vec3::Y * set)
}

pub(crate) fn lip_columns() -> impl Iterator<Item = f32> {
    (0..COLUMNS).map(|i| (float(i) - 2.0) * 0.4)
}

pub(super) fn parting(u: f32) -> f32 {
    (1.0 - u.powi(4)).max(0.0).sqrt()
}

impl Lips {
    pub(super) fn corner(&self, smile: f32, right: bool) -> Vec3 {
        let [broad, deep] = self.ends;
        let (half, end) = if smile > 0.0 {
            (0.8 * self.lift, broad)
        } else {
            (-self.lift, deep)
        };
        let half = Vec3::Y * half;
        let far = smile.abs() * 2.0;
        let pull = (half * far.min(1.0)).lerp(end, (far - 1.0).max(0.0));
        if right { pull } else { mirrored(pull) }
    }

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
