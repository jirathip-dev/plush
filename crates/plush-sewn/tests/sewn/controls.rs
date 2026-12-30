use std::ops::Range;
use std::sync::Arc;

use loom_render::{Mat4, Vec3};
use plush_loom::{Control, Face, Gaze, Sides};
use plush_sewn::pattern::{Bone, Build, Piece, Reach};
use plush_sewn::{Fabric, Sewn};

use super::acted::{Acted, CAST, CONTROLS, apart, most, only, pulled, shown};
use super::solid::Solid;
use super::{faced, idle, plain};
use crate::baked;

pub const BROWS: Range<u8> = 83..85;
const CORNERS: Range<u8> = 85..87;

pub fn lies(toy: &Acted, joints: &Range<u8>, face: Face, right: bool) -> Option<(f32, f32)> {
    let own = |i: &usize| {
        let here = toy.face.at.get(*i).is_some_and(|p| (p.x > 0.0) == right);
        here && pulled(&toy.face, *i, joints) > 0.2
    };
    let now = toy.shows(face);
    let thread: Vec<Vec3> = (0..now.len())
        .filter(own)
        .filter_map(|i| now.get(i).copied())
        .collect();
    let start = (Vec3::MAX, Vec3::MIN);
    let (low, high) = thread
        .iter()
        .fold(start, |(low, high), p| (low.min(*p), high.max(*p)));
    let body = toy.body.posed(&toy.sewn.palette(&idle(), &plain()));
    let behind = |tri: &&[usize; 3]| {
        let [a, b, c] = body.corners(tri).map(Vec3::truncate);
        let (least, most) = (a.min(b).min(c), a.max(b).max(c));
        least.cmple(high.truncate()).all() && most.cmpge(low.truncate()).all()
    };
    let body = body.only(body.tris.iter().filter(behind).copied().collect());
    let deep = thread.iter().map(|p| {
        let on = body.crossings(*p, Vec3::Z);
        on.filter(|on| on.abs() < 0.15 * toy.sewn.height())
            .max_by(f32::total_cmp)
    });
    let deep: Vec<f32> = deep.collect::<Option<_>>()?;
    let under = deep.iter().filter(|on| **on > 0.0).count();
    let share = |count: usize| f32::from(u16::try_from(count).unwrap_or(u16::MAX));
    let high = deep.iter().fold(0.0_f32, |high, on| high.max(-on));
    Some((share(under) / share(deep.len()), high / toy.sewn.height()))
}

pub fn stays(toy: &Acted, joints: &Range<u8>, face: Face, what: &str) {
    for right in [false, true] {
        let own = lies(toy, joints, face, right);
        assert!(
            own.is_some_and(|(under, high)| under < 0.65 && high < 0.07),
            "{} {what}, right {right}: {own:?}",
            toy.name
        );
    }
}

#[test]
fn a_toy_shows_a_control_or_says_that_it_does_not() {
    let mut missing = Vec::new();
    for toy in CAST.iter() {
        for control in CONTROLS {
            let face = only(control, Sides::both(0.8));
            let mut far = most(&toy.moved(face));
            if control == Control::Open {
                far = far.max(jaw(toy, face));
            }
            let shows = toy.sewn.shows(control);
            assert_eq!(shows, far > 1e-3, "{} {control:?}: {far}", toy.name);
            let unshown = toy.sewn.unshown(&face);
            assert_eq!(unshown.contains(&control), !shows, "{}", toy.name);
            if !shows {
                missing.push(control);
            }
        }
    }
    missing.dedup();
    assert_eq!(missing, [Control::Raise, Control::Knit, Control::Smile]);
}

fn jaw(toy: &Acted, face: Face) -> f32 {
    let [rest, now] = [Face::default(), face].map(|face| shown(&toy.sewn, &toy.body, face));
    most(&apart(&rest, &now, toy.sewn.height()))
}

#[test]
fn a_mouth_that_cannot_open_keeps_its_thread_still() {
    let Some(toy) = CAST.first() else { return };
    let mut pattern = toy.pattern.clone();
    if let Some(mouth) = &mut pattern.face.mouth {
        mouth.open = 0.0;
    }
    let sewn = baked::bare(&pattern);
    let all = Solid::of(sewn.meshes(true), |_| true);
    assert!(!sewn.shows(Control::Open) && sewn.shows(Control::Smile));
    for smile in [-1.0, -0.5, 0.0, 0.5, 1.0] {
        let shut = only(Control::Smile, Sides::both(smile));
        for open in [0.2, 1.0, 1.3] {
            let face = Face { open, ..shut };
            assert_eq!(sewn.unshown(&face), [Control::Open]);
            let [was, now] = [shut, face].map(|face| shown(&sewn, &all, face));
            assert_eq!(was, now, "smile {smile}, open {open}");
        }
    }
}

#[test]
fn a_jaw_opens_only_if_it_moves_the_cloth() {
    let stuff = Fabric::FELT.dyed([0.5; 3]);
    let mut bare = Build::default().pattern(stuff);
    bare.face.mouth = None;
    let ball = Piece::ball(Bone::Jaw, Vec3::Z * 0.3, Vec3::splat(0.25));
    let cut = ball.hollow();
    let buried = Piece::ball(Bone::Jaw, Vec3::ZERO, Vec3::splat(0.05));
    for (jaws, opens) in [
        (vec![], false),
        (vec![cut], false),
        (vec![cut.loose(stuff)], false),
        (vec![ball], true),
        (vec![ball.loose(stuff)], true),
        (vec![cut, ball], true),
        (vec![buried], false),
        (vec![buried, ball], true),
    ] {
        let sewn = baked::bare(&bare.clone().with(jaws.clone()));
        let all = Solid::of(sewn.meshes(true), |_| true);
        let face = only(Control::Open, Sides::both(1.0));
        let [rest, now] = [Face::default(), face].map(|face| shown(&sewn, &all, face));
        let far = most(&apart(&rest, &now, sewn.height()));
        assert_eq!(far > 1e-3, opens, "{jaws:?}: {far}");
        assert_eq!(sewn.shows(Control::Open), opens, "{jaws:?}");
        assert_eq!(sewn.unshown(&face).is_empty(), opens, "{jaws:?}");
    }
}

#[test]
fn one_side_acts_while_the_other_rests() {
    for toy in CAST.iter() {
        for control in CONTROLS {
            if matches!(control, Control::Gaze | Control::Open) || !toy.sewn.shows(control) {
                continue;
            }
            for right in [false, true] {
                let mut amount = Sides::default();
                if right {
                    amount.right = 0.8;
                } else {
                    amount.left = 0.8;
                }
                let moved = toy.moved(only(control, amount));
                let side = if right { 1.0 } else { -1.0 };
                let on = |own: bool| {
                    let sides = toy.face.at.iter().zip(&moved);
                    let far = sides.filter(|(p, _)| (p.x * side > 0.0) == own);
                    far.map(|(_, far)| *far).fold(0.0, f32::max)
                };
                assert!(on(true) > 1e-3, "{} {control:?} {right}", toy.name);
                assert!(on(false) < 1e-6, "{} {control:?} {right}", toy.name);
            }
        }
    }
}

#[test]
fn a_shy_toy_moves_less_than_a_bright_one() {
    let Some(toy) = CAST.first() else { return };
    let [still, shy, bright] = [0.0, 0.4, 1.4].map(|amount| {
        let mut pattern = toy.pattern.clone();
        pattern.face.reach = Reach {
            blink: amount,
            ..Reach::of(amount)
        };
        baked::bare(&pattern)
    });
    for control in CONTROLS {
        let face = only(control, Sides::both(0.5));
        let far = |sewn: &Arc<Sewn>| {
            let [rest, now] = [Face::default(), face].map(|face| shown(sewn, &toy.face, face));
            most(&apart(&rest, &now, sewn.height()))
        };
        let own = [&still, &shy, &toy.sewn, &bright].map(far);
        assert!(own[0] < 1e-6 && !still.shows(control), "{control:?}");
        assert!(own.is_sorted_by(|a, b| a < b), "{control:?}: {own:?}");
    }
}

#[test]
fn broken_controls_give_whole_joints() {
    let Some(toy) = CAST.first() else { return };
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 1e38] {
        let mut broken = toy.pattern.clone();
        broken.face.reach = Reach::of(bad);
        let broken = baked::bare(&broken);
        for control in CONTROLS {
            let mut face = only(control, Sides::both(bad));
            for gaze in [
                face.gaze,
                Gaze {
                    at: Vec3::splat(bad),
                    pull: 1.0,
                },
            ] {
                face.gaze = gaze;
                for sewn in [&toy.sewn, &broken] {
                    let palette = sewn.palette(&idle(), &faced(face));
                    assert!(palette.iter().all(Mat4::is_finite), "{control:?} {bad}");
                }
            }
        }
    }
}

#[test]
fn thread_stays_on_the_cloth_at_the_end_of_every_control() {
    let ends = [
        (Control::Raise, BROWS),
        (Control::Knit, BROWS),
        (Control::Smile, CORNERS),
    ];
    for toy in CAST.iter() {
        for (control, joints) in &ends {
            for amount in [-1.0, -0.5, 0.5, 1.0] {
                if !toy.sewn.shows(*control) {
                    continue;
                }
                let face = only(*control, Sides::both(amount));
                stays(toy, joints, face, &format!("{control:?} {amount}"));
            }
        }
    }
}

#[test]
fn a_brow_stays_on_the_cloth_however_raise_and_knit_are_set_together() {
    for toy in CAST.iter().filter(|toy| toy.sewn.shows(Control::Raise)) {
        for raise in [-1.0, -0.5, 0.2, 0.4, 0.55, 0.7, 0.85, 1.0] {
            for knit in [-1.0, -0.75, -0.5, -0.25, 0.5, 1.0] {
                let face = Face {
                    raise: Sides::both(raise),
                    ..only(Control::Knit, Sides::both(knit))
                };
                stays(toy, &BROWS, face, &format!("raise {raise}, knit {knit}"));
            }
        }
    }
}
