use std::ops::Range;
use std::sync::Arc;

use loom_render::Vec3;
use plush_loom::{Control, Face, Gaze, Sides};
use plush_sewn::pattern::EyeKind;
use plush_sewn::{Fabric, Pattern, Sewn};

use super::acted::{only, pulled};
use super::solid::Solid;
use super::{faced, idle};
use crate::baked;
use crate::toys;

const IRIS: Range<u8> = 77..79;
const LIDS: Range<u8> = 79..83;
const PAINT: Range<u8> = 87..89;

fn painted() -> Vec<Pattern> {
    let toys = toys::all().into_iter().map(|(_, pattern)| pattern);
    let own: Vec<_> = toys
        .filter(|toy| toy.face.eye.kind == EyeKind::Painted)
        .collect();
    assert_ne!(own.len(), 0);
    own
}

fn backed(toy: &Pattern, wide: f32) -> Sight {
    let mut toy = toy.clone();
    toy.face.eye.backing = Some((Fabric::FELT.dyed([0.9; 3]), wide));
    Sight::of(&toy)
}

struct Sight {
    sewn: Arc<Sewn>,
    all: Solid,
    low: Vec3,
    high: Vec3,
}

impl Sight {
    fn of(pattern: &Pattern) -> Self {
        let sewn = baked::bare(pattern);
        let all = Solid::of(sewn.meshes(true), |_| true);
        let on = |tri: &&[usize; 3]| tri.iter().all(|i| pulled(&all, *i, &PAINT) > 0.5);
        let paint = all.only(all.tris.iter().filter(on).copied().collect());
        let (low, high) = paint.box_of();
        Self {
            sewn,
            all,
            low,
            high,
        }
    }

    fn seen(&self, joints: &Range<u8>, face: Face) -> Vec<Vec3> {
        let now = self.all.posed(&self.sewn.palette(&idle(), &faced(face)));
        let round = (self.high.y - self.low.y) * 0.5;
        let middle = self.high - round * Vec3::new(0.74, 1.0, 0.0);
        let near = |tri: &&[usize; 3]| {
            let corners = now.corners(tri);
            corners.iter().any(|p| p.distance(middle) < 3.0 * round)
        };
        let near: Vec<_> = now.tris.iter().filter(near).copied().collect();
        let own = |tri: &&[usize; 3]| tri.iter().all(|i| pulled(&now, *i, joints) > 0.5);
        let part = now.only(near.iter().filter(own).copied().collect());
        let rest = now.only(near.iter().filter(|tri| !own(tri)).copied().collect());
        let grid = (-12..=12_i16).flat_map(|i| (-12..=12_i16).map(move |j| (i, j)));
        let from = grid.map(|(i, j)| {
            let on = Vec3::new(f32::from(i), f32::from(j), 0.0) * (round / 10.0);
            middle + on + Vec3::Z
        });
        let bare = |from: &Vec3| {
            part.met(*from, Vec3::NEG_Z).is_some_and(|(own, _)| {
                let over = rest.met(*from, Vec3::NEG_Z);
                over.is_none_or(|(over, _)| own < over)
            })
        };
        from.filter(bare).collect()
    }
}

fn middle(seen: &[Vec3]) -> Vec3 {
    let count = u16::try_from(seen.len()).unwrap_or(u16::MAX);
    seen.iter().sum::<Vec3>() / f32::from(count.max(1))
}

#[test]
fn a_painted_eye_shows_over_its_disc_and_looks_about() {
    for toy in painted() {
        let bare = Sight::of(&toy).seen(&IRIS, Face::default()).len();
        assert!(bare > 40, "{bare}");
        for wide in [1.0, 1.45, 2.0] {
            let sight = backed(&toy, wide);
            assert!(sight.sewn.shows(Control::Gaze));
            let looking = |x: f32, y: f32| {
                let at = Vec3::new(x, y, 20.0);
                let seen = sight.seen(&IRIS, Face::default().looking(Gaze { at, pull: 1.0 }));
                let count = seen.len();
                assert!(count * 3 > bare * 2, "{wide}: {count} of {bare}");
                middle(&seen)
            };
            let round = (sight.high.y - sight.low.y) * 0.5;
            let (left, right) = (looking(-30.0, 0.0), looking(30.0, 0.0));
            let (low, high) = (looking(0.0, -30.0), looking(0.0, 30.0));
            assert!(right.x - left.x > 0.1 * round, "{wide}: {left}, {right}");
            assert!(high.y - low.y > 0.05 * round, "{wide}: {low}, {high}");
        }
    }
}

#[test]
fn lids_shut_over_a_painted_eye_with_a_disc() {
    let faces = [
        only(Control::Blink, Sides::both(1.0)),
        only(Control::Wide, Sides::both(-1.0)),
    ];
    for wide in [1.0, 1.45, 2.0] {
        for toy in painted() {
            let sight = backed(&toy, wide);
            for face in faces {
                for joints in [&IRIS, &PAINT] {
                    assert_eq!(sight.seen(joints, face).len(), 0, "{wide}: {face:?}");
                }
                assert!(sight.seen(&LIDS, face).len() > 150, "{wide}: {face:?}");
            }
        }
    }
}
