use std::ops::Range;

use loom_render::Vec3;
use plush_loom::{Control, Face, Gaze, Look, Sides};
use plush_sewn::pattern::EyeKind;

use super::acted::{Acted, CAST, only, pulled};
use super::solid::Solid;
use super::{idle, plain};

const EYES: Range<u8> = 77..79;
const LIDS: Range<u8> = 79..83;
const BEHIND: Range<u8> = 87..89;

struct Blinker<'a> {
    toy: &'a Acted,
    sight: Solid,
    lids: Solid,
}

impl<'a> Blinker<'a> {
    fn of(toy: &'a Acted) -> Self {
        let painted = toy.pattern.face.eye.kind == EyeKind::Painted;
        let on = |joints: &Range<u8>| {
            let tris = toy.face.tris.iter().copied();
            let own = |tri: &[usize; 3]| tri.iter().all(|i| pulled(&toy.face, *i, joints) > 0.5);
            tris.filter(own).collect::<Vec<_>>()
        };
        let mut eyes = on(&EYES);
        if painted {
            eyes.extend(on(&BEHIND));
        }
        Self {
            toy,
            sight: toy.face.only(eyes),
            lids: toy.face.only(on(&LIDS)),
        }
    }

    fn seen(&self, face: Face, along: Vec3) -> u16 {
        let palette = self.toy.sewn.palette(&idle(), &Look { face, ..plain() });
        let [eyes, lids] = [&self.sight, &self.lids].map(|part| part.posed(&palette));
        let (low, high) = self.sight.box_of();
        let round = (high.y - low.y) * 0.5;
        let aside = Vec3::Y.cross(along).normalize();
        let up = along.cross(aside);
        let mut seen = 0;
        for middle in [low + round, high - round] {
            for (i, j) in (-10..=10_i16).flat_map(|i| (-10..=10_i16).map(move |j| (i, j))) {
                let on = (aside * f32::from(i) + up * f32::from(j)) * (round * 0.14);
                let from = middle + on - along * self.toy.sewn.height();
                let bare = eyes.met(from, along).is_some_and(|(eye, _)| {
                    let lid = lids.met(from, along);
                    lid.is_none_or(|(lid, _)| eye < lid)
                });
                seen += u16::from(bare);
            }
        }
        seen
    }
}

#[test]
fn a_full_blink_hides_every_kind_of_eye_and_a_half_blink_does_not() {
    let shut = only(Control::Blink, Sides::both(1.0));
    let look = |x: f32, y: f32| Gaze {
        at: Vec3::new(x, y, 20.0),
        pull: 1.0,
    };
    let both = Sides::both(1.0);
    let faces = [
        shut,
        shut.looking(look(30.0, 6.0)),
        shut.looking(look(-10.0, -30.0)),
        Face { wide: both, ..shut },
        Face {
            squint: both,
            ..shut
        },
        only(Control::Wide, Sides::both(-1.0)),
    ];
    let ways = [(0.0, 0.0), (0.6, 0.0), (-0.6, 0.0), (0.0, -0.4), (0.0, 0.4)];
    let mut kinds = Vec::new();
    for toy in CAST.iter() {
        let kind = toy.pattern.face.eye.kind;
        kinds.push(kind);
        let eyes = Blinker::of(toy);
        for (x, y) in ways {
            let along = Vec3::new(x, y, -1.0).normalize();
            let rest = eyes.seen(Face::default(), along);
            let half = eyes.seen(only(Control::Blink, Sides::both(0.5)), along);
            assert!(rest > 100, "{} {kind:?}: {rest}", toy.name);
            assert!(half > rest / 4 && half < rest, "{}: {half}", toy.name);
            for face in faces {
                let seen = eyes.seen(face, along);
                assert_eq!(seen, 0, "{} {kind:?} from {along}: {face:?}", toy.name);
            }
        }
    }
    for kind in [EyeKind::Bead, EyeKind::Button, EyeKind::Painted] {
        assert!(kinds.contains(&kind), "no toy with {kind:?} eyes");
    }
}
