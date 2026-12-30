use std::sync::Arc;

use loom_render::{Gpu, Instance, Mat4, Vec3};
use plush_sewn::fleece::POINTS;
use plush_sewn::pattern::Build;
use plush_sewn::{Fabric, Fabrics, Fibres, Place, Sewn};
use plushspec::{SoftField, SoftFrame, SoftMark, SoftMotion};

use super::follows::dented;
use super::pressed::named;
use super::{idle, needed, plain};
use crate::baked;

const SHARE: f32 = 0.02;

fn woolly(fabric: Fabric) -> Arc<Sewn> {
    baked::bare(&Build::default().pattern(fabric.dyed([0.8, 0.5, 0.3])))
}

struct Film {
    share: f32,
    toy: Arc<Sewn>,
    motion: SoftMotion,
    at: Vec3,
    hips: Mat4,
}

type Fibre = (Vec<Vec3>, [f32; 3]);

fn told(all: &[Fibres]) -> Vec<Fibre> {
    let each = all.iter().flat_map(|own| {
        let (points, _) = own.points.as_chunks::<POINTS>();
        points.iter().zip(&own.colours)
    });
    let place = |&[x, y, z, _]: &[f32; 4]| Vec3::new(x, y, z);
    let each = each.map(|(points, colour)| (points.iter().map(place).collect(), *colour));
    each.collect()
}

impl Film {
    fn new(fabric: Fabric) -> Self {
        let toy = woolly(fabric);
        let (at, out) = named(&toy, Place::Belly);
        let motion = dented(at, out, 0.2 * toy.height(), 0.05 * toy.height());
        let hips = toy.palette(&idle(), &plain());
        let hips = hips.first().copied().unwrap_or_default();
        Self {
            share: SHARE,
            toy,
            motion,
            at,
            hips,
        }
    }

    fn near(&self, frame: &SoftFrame) -> Vec<(Fibre, Fibre)> {
        let follower = self.toy.follower(&self.motion, true);
        let bent = follower.bent(&self.toy, frame, &idle(), &plain());
        let grown = follower.fibres(&self.toy, &bent, self.share);
        let [rest, now] =
            [self.toy.fibres(self.share), grown].map(|all| told(&all.unwrap_or_default()));
        assert_eq!(rest.len(), now.len());
        let both = rest.into_iter().zip(now);
        let near = |(rest, _): &(Fibre, Fibre)| {
            let root = rest.0.first().copied().unwrap_or(Vec3::NAN);
            root.distance(self.at) < 0.06 * self.toy.height()
        };
        let near: Vec<_> = both.filter(near).collect();
        assert!(near.len() > 40, "only {}", near.len());
        near
    }

    fn marked(&self, pressed: f32, wet: f32) -> SoftFrame {
        let mark = SoftMark {
            at: self.at.to_array(),
            radius: 0.14 * self.toy.height(),
            pressed,
            wet,
        };
        SoftFrame {
            marks: vec![mark],
            ..SoftFrame::default()
        }
    }
}

fn long(points: &[Vec3]) -> f32 {
    let root = points.first().copied().unwrap_or(Vec3::NAN);
    let far = points.iter().map(|at| at.distance(root));
    far.fold(0.0, f32::max)
}

fn mean(of: impl Iterator<Item = f32>) -> f32 {
    let (sum, count) = of.fold((0.0, 0.0_f32), |(sum, count), own| (sum + own, count + 1.0));
    sum / count.max(1.0)
}

#[test]
fn a_films_fibres_take_the_pose_as_the_skin_does() {
    for fabric in [Fabric::LAMBSWOOL, Fabric::BOILED] {
        let film = Film::new(fabric);
        for (rest, now) in film.near(&SoftFrame::default()) {
            for (rest, now) in rest.0.iter().zip(&now.0) {
                let off = film.hips.transform_point3(*rest).distance(*now);
                assert!(off < 2e-4, "{fabric:?}: {off} off");
            }
            let dark = Vec3::from(rest.1).distance(Vec3::from(now.1));
            assert!(dark <= 0.0, "{fabric:?}: another colour");
        }
    }
}

#[test]
fn a_films_fibres_go_into_a_dent_with_their_roots_and_stay_as_long() {
    let film = Film::new(Fabric::LAMBSWOOL);
    let calm = SoftFrame::default();
    let dent = film.motion.frames.first().unwrap_or(&calm);
    let field = SoftField::new(film.motion.grain, &dent.moved);
    let mut most = 0.0_f32;
    for (rest, now) in film.near(dent) {
        let [root, to] = [&rest, &now].map(|own| own.0.first().copied().unwrap_or(Vec3::NAN));
        let by = Vec3::from(field.at(root.to_array()));
        let went = to - film.hips.transform_point3(root);
        let off = went.distance(film.hips.transform_vector3(by));
        assert!(off < 0.004 * film.toy.height(), "{went} and not {by}");
        assert!((long(&rest.0) - long(&now.0)).abs() < 1e-4);
        most = most.max(went.length());
    }
    assert!(most > 0.04 * film.toy.height(), "{most}");
}

#[test]
fn a_films_fibres_lie_flat_under_a_press_and_rise_with_it() {
    for fabric in [Fabric::LAMBSWOOL, Fabric::BOILED] {
        let film = Film::new(fabric);
        let high = |pressed: f32| {
            let all = film.near(&film.marked(pressed, 0.0));
            mean(all.iter().map(|(_, now)| {
                let root = now.0.first().copied().unwrap_or(Vec3::NAN);
                let up = now.0.iter().map(|at| (*at - root).dot(Vec3::Z));
                up.fold(0.0, f32::max)
            }))
        };
        let steps = [1.0, 0.75, 0.5, 0.25, 0.0].map(high);
        assert!(steps.is_sorted(), "{fabric:?}: {steps:?}");
        let [flat, .., tall] = steps;
        assert!(flat < tall * 0.45, "{fabric:?}: {flat} of {tall}");
        let whole = film.near(&film.marked(1.0, 0.0));
        for (rest, now) in &whole {
            assert!((long(&rest.0) - long(&now.0)).abs() < 1e-3 * film.toy.height());
        }
    }
}

#[test]
fn a_films_wet_fibres_are_darker_and_come_together() {
    let mut film = Film::new(Fabric::LAMBSWOOL);
    film.share = 0.25;
    let dry = film.near(&film.marked(0.0, 0.0));
    let wet = film.near(&film.marked(0.0, 1.0));
    for ((_, dry), (_, wet)) in dry.iter().zip(&wet) {
        let [dry, wet] = [dry, wet].map(|own| own.1.iter().sum::<f32>());
        assert!((wet / dry - 0.55).abs() < 0.01, "{wet} of {dry}");
    }
    let close = 0.0025 * film.toy.height();
    let ends =
        |own: &Fibre| [own.0.first(), own.0.last()].map(|at| at.copied().unwrap_or(Vec3::NAN));
    let apart = |all: &[(Fibre, Fibre)]| {
        let all: Vec<_> = all.iter().map(|(_, now)| ends(now)).collect();
        let pairs = all.iter().enumerate().flat_map(|(i, own)| {
            let rest = all.iter().skip(i + 1);
            rest.map(move |[root, tip]| [own[0].distance(*root), own[1].distance(*tip)])
        });
        let beside: Vec<f32> = pairs
            .filter(|[roots, _]| *roots < close)
            .map(|[_, tips]| tips)
            .collect();
        assert!(beside.len() > 100, "only {} pairs", beside.len());
        mean(beside.into_iter())
    };
    let [dry, wet] = [apart(&dry), apart(&wet)];
    assert!(wet < dry * 0.8, "{wet} and not under {dry}");
}

fn beyond(told: usize, own: SoftMark, much: f32) -> SoftFrame {
    let far = SoftMark {
        at: [0.0, 100.0, 0.0],
        pressed: much,
        ..own
    };
    let mut marks = vec![far; told - 1];
    marks.push(own);
    SoftFrame {
        marks,
        ..SoftFrame::default()
    }
}

#[test]
fn a_film_and_the_live_toy_show_the_same_marks_however_many_are_told() {
    let film = Film::new(Fabric::LAMBSWOOL);
    let mut gpu = needed(Gpu::recording((64, 64)));
    let shown = film.toy.upload(&mut gpu.device, &mut Fabrics::default());
    let follower = film.toy.follower(&film.motion, true);
    let patches = follower.upload(&mut gpu.device, &shown);
    let live = |frame: &SoftFrame| {
        let bent = follower.bent(&film.toy, frame, &idle(), &plain());
        let mut all = patches.figures(&shown, &bent, Instance::new(Mat4::IDENTITY, [1.0; 4]));
        assert!(all.iter().all(|own| own.worn == bent.worn));
        all.pop().map_or_else(Vec::new, |own| own.worn)
    };
    let none = film.near(&SoftFrame::default());
    let strong = film.marked(1.0, 0.0);
    let pressed = film.near(&strong);
    assert_ne!(none, pressed);
    let one = strong.marks.first().copied();
    let one = one.unwrap_or_else(|| unreachable!("a mark"));
    let faint = SoftMark {
        pressed: 0.1,
        ..one
    };
    let lightly = film.near(&film.marked(0.1, 0.0));
    let at = |worn: &[loom_render::Worn]| worn.iter().filter(|own| own.at == film.at).count();
    for (told, left) in [(255, 1), (256, 1), (257, 0)] {
        let frame = beyond(told, one, 0.5);
        let worn = live(&frame);
        assert_eq!((worn.len(), at(&worn)), (told.min(256), 1), "{told}");
        assert!(
            film.near(&frame) == pressed,
            "{told}: the strong one is gone"
        );
        let frame = beyond(told, faint, 0.5);
        let worn = live(&frame);
        assert_eq!((worn.len(), at(&worn)), (told.min(256), left), "{told}");
        let want = if left == 1 { &lightly } else { &none };
        assert!(film.near(&frame) == *want, "{told}: another faint one");
    }
}
