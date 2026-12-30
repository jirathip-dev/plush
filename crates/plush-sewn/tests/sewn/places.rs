use loom_render::{Level, Mat4, Posed, Touch, Touchable, Vec3, touch};
use plush_loom::Expression;
use plush_sewn::pattern::{Build, Ears, NoseMark, Snout, Tail};
use plush_sewn::toy::{Stride, seated};
use plush_sewn::{Fabric, Garment, Outfit, Pattern, Place, Prop, Sewn, Surface};
use plushspec::PlushRigPose;

use super::dents::beside;
use super::solid::{Solid, away};
use super::{idle, plain};
use crate::baked;
use crate::{outfits, toys};

pub fn bare() -> Pattern {
    Build::default().pattern(Fabric::FELT.dyed([0.5; 3]))
}

/// What a hand can touch of a toy, close by and from afar.
pub fn both(pattern: &Pattern) -> [(bool, Surface); 2] {
    let toy = baked::bare(pattern);
    [true, false].map(|near| (near, toy.surface(near)))
}

pub fn head_of(pattern: &Pattern) -> Vec3 {
    Vec3::from(pattern.rig.hips) + Vec3::from(pattern.rig.head)
}

/// The skin of `patch`, and any pile over it, met by a small ball at `at`.
pub fn met(patch: &Posed, at: Vec3) -> Option<Touch> {
    let ball = still(&Touchable::hull(&[at], &[[0; 3]], 0.01))?;
    touch(patch, &ball, 5.0, Level::Exact)
}

pub fn still(skin: &Touchable) -> Option<Posed> {
    skin.pose(Mat4::IDENTITY, &[])
}

pub fn at_rest(surface: &Surface, name: impl AsRef<str>) -> Vec3 {
    let spot = surface
        .named(name)
        .and_then(|spot| still(&surface.touchable())?.at(spot));
    spot.map_or(Vec3::NAN, |spot| spot.at)
}

fn placements() -> [Mat4; 2] {
    let turned = Mat4::from_rotation_y(2.1) * Mat4::from_rotation_x(0.3);
    let far = Mat4::from_translation(Vec3::new(-7.0, 1.5, 12.0));
    [
        Mat4::IDENTITY,
        far * turned * Mat4::from_scale(Vec3::splat(0.6)),
    ]
}

fn poses(pattern: &Pattern) -> [PlushRigPose; 4] {
    let stride = Stride::of(pattern);
    let mut wave = idle();
    (wave.arm_r, wave.elbow_r, wave.lean) = ([-160.0, 34.0], 18.0, 12.0);
    [
        idle(),
        seated(&pattern.shape(), &idle(), 0.0),
        stride.pose(&idle(), stride.step * 0.7, 1.0),
        wave,
    ]
}

fn on_the_skin(name: &str, pattern: &Pattern, toy: &Sewn, near: bool) {
    let surface = toy.surface(near);
    let (skin, drawn) = (surface.touchable(), Solid::of(toy.meshes(near), |_| true));
    let mut look = plain();
    look.face = Expression::Happy.face();
    for (i, pose) in poses(pattern).iter().enumerate() {
        let palette = toy.palette(pose, &look);
        let bent = drawn.posed(&palette);
        for place in placements() {
            let posed = skin.pose(place, &palette);
            let mut now = bent.clone();
            now.at
                .iter_mut()
                .for_each(|at| *at = place.transform_point3(*at));
            for (word, spot) in surface.names() {
                let told = format!("{name} near={near} {word} in pose {i}");
                let spot = posed.as_ref().and_then(|posed| posed.at(spot));
                assert!(spot.is_some(), "{told}: nowhere");
                let Some(spot) = spot else { continue };
                let tris = now.tris.iter().map(|tri| now.corners(tri));
                let off = tris.map(|tri| (away(spot.at, tri), tri));
                let close: Vec<_> = off.filter(|(off, _)| *off < 2e-5).collect();
                assert!(!close.is_empty(), "{told}: off the skin");
                let out = |[a, b, c]: [Vec3; 3]| (b - a).cross(c - a).dot(spot.faces) > 0.0;
                assert!(close.iter().any(|(_, tri)| out(*tri)), "{told}: faces in");
                assert!((spot.faces.length() - 1.0).abs() < 1e-4, "{told}");
            }
        }
    }
}

#[test]
fn every_place_is_on_the_drawn_skin_in_any_pose_and_placement() {
    let wears = outfits::all().into_iter().cycle();
    beside(
        toys::all().into_iter().zip(wears),
        |((name, pattern), (_, outfit))| {
            let toy = baked::dressed(&pattern, &outfit);
            for near in [true, false] {
                on_the_skin(name, &pattern, &toy, near);
            }
        },
    );
}

#[test]
fn a_toy_has_the_places_that_its_pattern_has_and_no_others() {
    use Place::{LeftEar, Nose, RightEar, TailTip};
    let lacks: [(&str, &[Place]); 8] = [
        ("shaggy", &[]),
        ("velvet", &[]),
        ("knitted", &[]),
        ("wide", &[Nose, LeftEar, RightEar, TailTip]),
        ("winged", &[LeftEar, RightEar]),
        ("spiny", &[LeftEar, RightEar, TailTip]),
        ("person", &[TailTip]),
        ("robot", &[Nose, TailTip]),
    ];
    beside(
        toys::all().into_iter().zip(lacks),
        |((name, pattern), (known, lacks))| {
            assert_eq!(name, known);
            let toy = baked::bare(&pattern);
            for near in [true, false] {
                let surface = toy.surface(near);
                for place in Place::ALL {
                    let has = surface.named(place).is_some();
                    assert_eq!(has, !lacks.contains(&place), "{name} {near} {place:?}");
                    assert_eq!(
                        surface.touchable().named(place.name()),
                        surface.named(place)
                    );
                }
                assert_eq!(surface.names().count(), 12 - lacks.len(), "{name}");
            }
        },
    );
}

pub fn plush(build: &Build, snout: Snout, ears: f32, tail: f32) -> Pattern {
    let mut toy = build
        .pattern(Fabric::FELT.dyed([0.5; 3]))
        .snout(&snout)
        .ears(&Ears {
            size: Vec3::new(0.18, ears, 0.08),
            ..Ears::default()
        })
        .tail(&Tail {
            length: tail,
            ..Tail::default()
        });
    let on = |nose: NoseMark| NoseMark {
        at: loom_render::Vec2::new(0.0, -snout.drop),
        ..nose
    };
    toy.face.nose = toy.face.nose.map(on);
    toy
}

#[test]
fn the_places_follow_a_change_of_design() {
    let build = Build::default();
    let long = Snout {
        size: Vec3::new(0.30, 0.24, 0.60),
        ..Snout::default()
    };
    let tall = Build {
        leg: [0.60, 0.13, 0.12],
        torso: build.torso * Vec3::new(1.0, 1.0, 1.5),
        ..build
    };
    let toys = [
        plush(&build, Snout::default(), 0.21, 0.13),
        plush(&build, long, 0.60, 0.50),
        plush(&tall, Snout::default(), 0.21, 0.13),
    ];
    let [first, longer, taller] = toys.map(|pattern| baked::bare(&pattern).surface(true));
    let moved = |to: &Surface, place| at_rest(to, place) - at_rest(&first, place);
    let ahead = 0.62 * (0.60 - 0.26);
    let nose = moved(&longer, Place::Nose);
    assert!(
        (nose.z - ahead).abs() < 0.03 && nose.y.abs() < 0.03,
        "{nose}"
    );
    assert!(moved(&longer, Place::RightEar).y > 0.25);
    assert!(moved(&longer, Place::TailTip).z < -0.25);
    assert!(moved(&longer, Place::Belly).length() < 0.01);
    let belly = moved(&taller, Place::Belly);
    assert!((belly.z - 0.145).abs() < 0.01 && belly.y > 0.25, "{belly}");
    let back = moved(&taller, Place::Back);
    assert!((back.z + 0.145).abs() < 0.02, "{back}");
    let sole = moved(&taller, Place::LeftSole);
    assert!(sole.y.abs() < 0.03 && sole.x < 0.0, "{sole}");
}

#[test]
fn the_nose_is_where_the_head_ends_ahead() {
    for (name, pattern) in toys::all() {
        let toy = baked::bare(&pattern);
        let surface = toy.surface(true);
        let nose = at_rest(&surface, Place::Nose);
        let all = toy.meshes(true).iter().flat_map(|mesh| &mesh.vertices);
        let beside = all
            .map(|vertex| Vec3::from(vertex.at))
            .filter(|at| (*at - nose).truncate().length() < 0.1 * toy.height());
        let ahead = beside.map(|at| at.z - nose.z).fold(f32::MIN, f32::max);
        let most = 0.004 * toy.height();
        assert!(nose.is_nan() || ahead < most, "{name}: {ahead} ahead");
    }
}

#[test]
fn left_and_right_are_twins_and_agree_with_the_arms_of_a_pose() {
    for (name, pattern) in toys::all() {
        let toy = baked::bare(&pattern);
        let surface = toy.surface(true);
        for (left, right) in [
            (Place::LeftCheek, Place::RightCheek),
            (Place::LeftPalm, Place::RightPalm),
            (Place::LeftSole, Place::RightSole),
            (Place::LeftEar, Place::RightEar),
        ] {
            let [a, b] = [left, right].map(|place| at_rest(&surface, place));
            let off = a.distance(b * Vec3::new(-1.0, 1.0, 1.0));
            assert!(a.is_nan() || off < 0.01 && a.x < 0.0, "{name}: {a} {b}");
        }
        let skin = surface.touchable();
        let palm = |pose: &PlushRigPose, place| {
            let posed = skin.pose(Mat4::IDENTITY, &toy.palette(pose, &plain()));
            let spot = surface.named(place).and_then(|spot| posed?.at(spot));
            spot.map_or(Vec3::NAN, |spot| spot.at)
        };
        let mut raised = idle();
        raised.arm_l = [-160.0, -34.0];
        let up = |place| palm(&raised, place).y - palm(&idle(), place).y;
        assert!(up(Place::LeftPalm) > 0.05 * toy.height(), "{name}");
        assert!(up(Place::RightPalm).abs() < 1e-4, "{name}");
        let socket = toy.sockets(&idle()).hands;
        let held = socket.map(|hand| hand.w_axis.truncate());
        for (hand, place) in held.iter().zip([Place::LeftPalm, Place::RightPalm]) {
            let off = hand.distance(palm(&idle(), place));
            assert!(off < 0.08 * toy.height(), "{name} {place:?}: {off}");
        }
    }
}

#[test]
fn clothes_and_shoes_are_the_skin_and_what_is_held_is_not() {
    let felt = Fabric::FELT.dyed([0.5; 3]);
    let pattern = plush(&Build::default(), Snout::default(), 0.21, 0.13);
    let bare = baked::bare(&pattern).surface(true);
    let worn = Outfit::default()
        .with(Garment::boots(felt))
        .with(Garment::gloves(felt))
        .with(Garment::robe(felt))
        .with(Garment::cape(felt));
    let both = worn.clone().bearing(Prop::kite_shield(felt, felt));
    let [worn, both] = [worn, both].map(|worn| baked::dressed(&pattern, &worn).surface(true));
    let by = |place| at_rest(&worn, place) - at_rest(&bare, place);
    assert!(by(Place::Belly).z > 0.01, "{}", by(Place::Belly));
    assert!(by(Place::Back).z < -0.01, "{}", by(Place::Back));
    assert!(by(Place::RightSole).y < -0.004, "{}", by(Place::RightSole));
    assert!(by(Place::LeftPalm).length() > 0.01);
    assert!(by(Place::Nose).length() < 0.01);
    let off = at_rest(&both, Place::LeftPalm).distance(at_rest(&worn, Place::LeftPalm));
    assert!(off < 0.01, "the shield was taken for the palm: {off}");
}
