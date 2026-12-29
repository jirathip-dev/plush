use loom_render::Vec3;
use plush_sewn::toy::{Stride, worn};
use plush_sewn::{Marks, Outfit, Place, Sewn};
use plushspec::{PlushRigPose, SoftFrame, SoftMark, SoftMotion};

use super::pressed::{Press, SECONDS, film, named};
use super::{idle, plain};
use crate::toys;

const PRESS: Press = Press {
    place: Place::Belly,
    ball: 0.055,
    deep: 0.045,
};
const FRAMES: u16 = 40;

fn once(seconds: f32) -> f32 {
    (1.0 - (seconds - 0.6).abs() * 3.0).max(-1.0)
}

fn never(_: f32) -> f32 {
    -1.0
}

fn still(_: f32) -> PlushRigPose {
    idle()
}

fn furthest(frame: &SoftFrame) -> f32 {
    let far = frame.moved.iter().map(|own| Vec3::from(own.by).length());
    far.fold(0.0, f32::max)
}

fn deepest(motion: &SoftMotion) -> &SoftFrame {
    let frames = motion.frames.iter();
    let deepest = frames.max_by(|a, b| furthest(a).total_cmp(&furthest(b)));
    deepest.unwrap_or_else(|| unreachable!("no frame"))
}

const WHERE_THE_SIMULATED_BODY_IS: f32 = 0.12;

struct Left {
    was: f32,
    is: f32,
    last: f32,
    most: f32,
}

impl Left {
    fn of(toy: &Sewn, press: Press, frames: u16, way: impl Fn(f32) -> f32) -> Self {
        let tall = toy.height();
        let motion = film(toy, still, press, frames, way);
        let follower = toy.follower(&motion, true);
        let palette = toy.palette(&idle(), &plain());
        let (rest, out) = named(toy, press.place);
        let [at, away] = [0.0, 0.1].map(|off| toy.carried(&palette, rest + out * off * tall));
        let out = (away - at).normalize();
        let ball = at + out * (press.ball - press.deep) * tall;
        let deep = deepest(&motion);
        let [was, is] = [&SoftFrame::default(), deep].map(|frame| {
            let bent = follower.bent(toy, frame, &idle(), &plain());
            let all = follower.vertices(toy, &bent);
            let own = toy.meshes(true).iter().flat_map(|mesh| &mesh.vertices);
            let own = own.zip(&all).filter(|(was, _)| {
                let off = rest.distance(was.at.into());
                off < WHERE_THE_SIMULATED_BODY_IS * tall
            });
            let off = own.map(|(_, now)| ball.distance(now.at.into()));
            press.ball - off.fold(f32::INFINITY, f32::min) / tall
        });
        Self {
            was,
            is,
            last: motion.frames.last().map_or(f32::MAX, furthest) / tall,
            most: furthest(deep) / tall,
        }
    }
}

#[test]
fn skin_gives_way_to_what_a_simulation_presses_on_it_and_comes_back() {
    for (name, pattern) in toys::all() {
        let toy = Sewn::new(&pattern);
        let surface = toy.surface(true);
        for place in [Place::Belly, Place::RightCheek, Place::LeftSole] {
            if surface.named(place).is_none() {
                continue;
            }
            let own = Left::of(&toy, Press { place, ..PRESS }, FRAMES, once);
            let Left { was, is, last, .. } = own;
            assert!(was > 0.030, "{name} {place:?}: not in it, {was}");
            assert!(is < was * 0.45, "{name} {place:?}: {is} of {was} in it");
            assert!(last < 0.003, "{name} {place:?}: {last} left at the end");
        }
    }
}

#[test]
fn skin_gives_way_to_a_thin_ball_and_a_wide_one_to_a_jab_and_to_one_that_stays() {
    type Way = fn(f32) -> f32;
    let jab: Way = |t| if (0.2..0.3).contains(&t) { 1.0 } else { -1.0 };
    let stays: Way = |t| (t * 4.0 - 1.0).min(1.0);
    let slow: Way = once;
    let toy = Sewn::new(&toys::all().remove(1).1);
    for (kind, ball, deep, way, comes_back) in [
        ("thin", 0.03, 0.025, slow, true),
        ("wide", 0.11, 0.045, slow, true),
        ("jab", PRESS.ball, 0.045, jab, true),
        ("stays", PRESS.ball, 0.045, stays, false),
        ("there from the start", PRESS.ball, 0.045, |_| 1.0, false),
    ] {
        let press = Press {
            ball,
            deep,
            ..PRESS
        };
        let Left {
            was,
            is,
            last,
            most,
        } = Left::of(&toy, press, FRAMES, way);
        assert!(was > 0.02, "{kind}: not in it, {was}");
        assert!(is < was * 0.45, "{kind}: {is} of {was} left in it");
        assert!(most < 2.0 * PRESS.deep, "{kind}: thrown {most} far");
        if comes_back {
            assert!(last < 0.003, "{kind}: {last} left at the end");
        } else {
            assert!(last > 0.8 * most, "{kind}: {last} of {most} at the end");
        }
    }
}

#[test]
fn a_toy_that_acts_and_meets_nothing_is_saved_with_no_dent_however_fast() {
    for (name, pattern) in toys::all() {
        let toy = Sewn::new(&pattern);
        let stride = Stride::of(&pattern);
        let acts: [(&str, &dyn Fn(f32) -> PlushRigPose); 3] = [
            ("runs", &|t| {
                stride.run(&idle(), t * 4.0 * stride.leap(), 1.0)
            }),
            ("turns", &|t| PlushRigPose {
                view: t * 400.0,
                ..idle()
            }),
            ("stops", &|t| PlushRigPose {
                view: t.min(0.15) * 600.0,
                lean: if t < 0.15 { 0.0 } else { 14.0 },
                ..idle()
            }),
        ];
        for (act, pose) in acts {
            let motion = film(&toy, pose, PRESS, 8, never);
            for frame in &motion.frames {
                assert!(frame.is_still(), "{name} {act}: {}", furthest(frame));
            }
        }
    }
}

#[test]
fn a_dent_goes_along_with_a_toy_that_acts() {
    let toy = Sewn::dressed(&toys::all().remove(1).1, &Outfit::default());
    let turning = |t: f32| PlushRigPose {
        view: t * 90.0,
        lean: 6.0 * (t * 9.0).sin(),
        ..idle()
    };
    let [calm, acted] = [
        film(&toy, still, PRESS, 16, once),
        film(&toy, turning, PRESS, 16, once),
    ];
    let [calm, acted] = [&calm, &acted].map(deepest);
    let (was, is) = (furthest(calm), furthest(acted));
    assert!((is / was - 1.0).abs() < 0.25, "{is} and not {was}");
    let deep = |frame: &SoftFrame| {
        let most = frame.moved.iter();
        let most = most.max_by(|a, b| {
            Vec3::from(a.by)
                .length()
                .total_cmp(&Vec3::from(b.by).length())
        });
        most.map_or(Vec3::NAN, |own| Vec3::from(own.by))
    };
    let [was, is] = [deep(calm), deep(acted)].map(Vec3::normalize);
    assert!(was.dot(is) > 0.95, "{is} and not {was}");
}

#[test]
fn fibres_flatten_under_a_press_and_rise_again_slowly() {
    let toy = Sewn::new(&toys::all().remove(0).1);
    let press = Press {
        place: Place::Belly,
        ..PRESS
    };
    let motion = film(&toy, still, press, 96, once);
    let flat = |frame: &SoftFrame| {
        let all = frame.marks.iter().map(|mark| mark.pressed);
        all.fold(0.0, f32::max)
    };
    let all: Vec<f32> = motion.frames.iter().map(flat).collect();
    let [before, during, after] = [0..5, 12..17, 23..96].map(|own| all.get(own).unwrap_or(&[]));
    assert!(before.iter().all(|own| *own <= 0.0), "{before:?}");
    assert!(during.iter().all(|own| *own > 0.95), "{during:?}");
    assert!(after.iter().is_sorted_by(|a, b| a > b), "{after:?}");
    let rises = Marks::default().rises;
    let mut seconds = 0.0;
    for (own, next) in after.iter().zip(after.iter().skip(24)) {
        let left = 0.5_f32.powf(24.0 * SECONDS / rises);
        assert!(
            (next / own - left).abs() < 1e-3,
            "{seconds}: {own} to {next}"
        );
        seconds += SECONDS;
    }
    assert!(all.last() < Some(&0.2), "{all:?}");
    let (at, _) = named(&toy, Place::Belly);
    let marks = &deepest(&motion).marks;
    let near = |mark: &SoftMark| Vec3::from(mark.at).distance(at) < 0.06 * toy.height();
    assert!(!marks.is_empty() && marks.iter().all(near), "{marks:?}");
}

#[test]
fn marks_reach_every_figure_of_a_toy_and_any_other_that_grows_fibres() {
    let toy = Sewn::new(&toys::all().remove(0).1);
    let wet = SoftMark {
        at: [0.0, 0.7, 0.4],
        radius: 0.2,
        pressed: 0.3,
        wet: 0.9,
    };
    let motion = SoftMotion {
        schema_version: 1,
        id: "wet".into(),
        seconds: SECONDS,
        grain: 0.1,
        frames: vec![SoftFrame {
            marks: vec![wet; 3],
            ..SoftFrame::default()
        }],
    };
    let gpu = loom_render::Gpu::recording((64, 64));
    let mut gpu = gpu.unwrap_or_else(|e| unreachable!("{e}"));
    let shown = toy.upload(&mut gpu.device, &mut plush_sewn::Fabrics::default());
    let follower = toy.follower(&motion, true);
    let patches = follower.upload(&mut gpu.device, &shown);
    let place = loom_render::Instance::new(loom_render::Mat4::IDENTITY, [1.0; 4]);
    for frame in &motion.frames {
        let bent = follower.bent(&toy, frame, &idle(), &plain());
        let figures = patches.figures(&shown, &bent, place);
        assert_eq!(figures.len(), toy.meshes(true).len());
        assert!(figures.iter().all(|own| own.worn == worn(&frame.marks)));
    }
    let moss = worn(&[wet]);
    let told = moss.first().map(|own| (own.radius, own.pressed, own.wet));
    assert_eq!(told, Some((0.2, 0.3, 0.9)));
}
