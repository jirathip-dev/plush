use loom_render::{Level, Mat4, Touchable, Vec3, touch};
use plush_sewn::pattern::{Area, Bone, Build, Ears, Edge, Form, Patch, Piece};
use plush_sewn::stuff::{Pile, Weave};
use plush_sewn::{Fabric, Pattern, Place, Probe, Sewn, Surface};

use super::places::at_rest;

const LEVELS: [bool; 2] = [true, false];

fn bare() -> Pattern {
    Build::default().pattern(Fabric::FELT.dyed([0.5; 3]))
}

fn eared() -> Pattern {
    bare().ears(&Ears::default())
}

fn both(pattern: &Pattern) -> [(bool, Surface); 2] {
    let toy = Sewn::new(pattern);
    LEVELS.map(|near| (near, toy.surface(near)))
}

fn ear_root(pattern: &Pattern) -> Vec3 {
    Vec3::from(pattern.rig.hips) + Vec3::from(pattern.rig.head) + pattern.ear
}

#[test]
fn a_probe_of_one_ear_never_stops_at_the_other() {
    let from = Vec3::new(0.04, 0.09, 0.0);
    let [across, out] = [Vec3::NEG_X, Vec3::X].map(|way| Probe::new(Bone::Ear, from, way));
    let pattern = eared();
    let root = ear_root(&pattern);
    for (near, surface) in both(&pattern) {
        let surface = surface
            .marked("across", across)
            .marked("left across", across.left())
            .marked("right", out)
            .marked("left", out.left());
        for name in ["across", "left across"] {
            assert_eq!(surface.named(name), None, "{name} near={near}");
        }
        for (name, side) in [("right", 1.0), ("left", -1.0)] {
            let at = at_rest(&surface, name);
            let off = at * Vec3::new(side, 1.0, 1.0) - root - from;
            let told = format!("{name} near={near}: {off} off the start");
            assert!((0.05..0.11).contains(&off.x), "{told}");
            assert!(off.with_x(0.0).length() < 1e-3, "{told}");
        }
    }
}

#[test]
fn a_probe_of_an_ear_that_is_not_there_meets_no_scalp() {
    let mut pattern = eared();
    let ears = pattern.pieces.iter_mut();
    ears.filter(|piece| piece.bone == Bone::Ear)
        .for_each(|piece| piece.pair = false);
    let ways = [
        Vec3::X,
        Vec3::NEG_X,
        Vec3::Y,
        Vec3::NEG_Y,
        Vec3::Z,
        Vec3::NEG_Z,
    ];
    let starts = [Vec3::ZERO, Vec3::Y * 0.09, Vec3::new(-0.10, -0.10, 0.0)];
    for (near, mut surface) in both(&pattern) {
        for (way, at) in ways.iter().flat_map(|way| starts.map(|at| (*way, at))) {
            let probe = Probe::new(Bone::Ear, at, way);
            surface = surface.marked("left", probe.left());
            let found = surface.named("left");
            assert_eq!(found, None, "near={near}: from {at} along {way}");
        }
        let up = Probe::new(Bone::Ear, Vec3::Y * 0.09, Vec3::Y);
        let surface = surface.marked("right", up);
        assert!(surface.named("right").is_some(), "near={near}: no ear");
    }
}

fn places_of(toy: &Sewn) -> Vec<[f32; 3]> {
    let meshes = toy.meshes(false).iter();
    let vertices = meshes.flat_map(|mesh| &mesh.vertices);
    vertices.map(|vertex| vertex.at).collect()
}

#[test]
fn a_buried_piece_moves_no_ear_and_no_tail() {
    let hidden = |bone, at: [f32; 3]| Piece::ball(bone, at.into(), Vec3::splat(0.04)).blend(0.0);
    let tail = Piece::bar(Bone::Tail, Vec3::ZERO, Vec3::NEG_Z * 0.20, [0.06; 2]);
    let pattern = eared().with([tail]);
    let plain = Sewn::new(&pattern);
    for (piece, places) in [
        (
            hidden(Bone::Ear, [-0.20, -0.20, 0.0]),
            [Place::LeftEar, Place::RightEar],
        ),
        (hidden(Bone::Tail, [0.0, 0.0, 0.30]), [Place::TailTip; 2]),
    ] {
        let toy = Sewn::new(&pattern.clone().with([piece]));
        assert!(places_of(&toy) == places_of(&plain), "it is drawn");
        for near in LEVELS {
            let [was, now] = [&plain, &toy].map(|toy| toy.surface(near));
            for place in places {
                let off = at_rest(&was, place).distance(at_rest(&now, place));
                assert!(off < 1e-3, "near={near} {place:?}: moved by {off}");
            }
        }
    }
}

fn moved_skull(ahead: f32) -> Pattern {
    let mut pattern = bare();
    pattern.face.nose = None;
    let skull = pattern.pieces.iter_mut();
    skull
        .filter(|piece| piece.bone == Bone::Head)
        .for_each(|piece| piece.at.z += ahead);
    pattern
}

#[test]
fn a_nose_shows_beyond_the_skull_wherever_the_skull_is() {
    let ball = |z: f32| Piece::ball(Bone::Head, Vec3::Z * z, Vec3::splat(0.14)).blend(0.0);
    let plain = moved_skull(0.12);
    let enclosed = plain.clone().with([ball(0.39)]);
    let [was, now] = [&plain, &enclosed].map(Sewn::new);
    for near in LEVELS {
        let same = was.meshes(near) == now.meshes(near);
        assert!(same, "near={near}: it shows");
        let nose = now.surface(near).named(Place::Nose);
        assert_eq!(nose, None, "near={near}: a phantom nose");
    }
    for ahead in [-0.12, 0.0, 0.12] {
        let pattern = moved_skull(ahead);
        let skull = pattern.pieces.iter().find(|piece| piece.bone == Bone::Head);
        let deep = skull.map_or(f32::NAN, |piece| match piece.form {
            Form::Ball(size) => piece.at.z + size.z * 0.5,
            _ => f32::NAN,
        });
        let head = Vec3::from(pattern.rig.hips) + Vec3::from(pattern.rig.head);
        for (near, surface) in both(&pattern.with([ball(deep)])) {
            let off = at_rest(&surface, Place::Nose) - head;
            let told = format!("skull {ahead} near={near}: {off}");
            let most = if near { 0.01 } else { 0.04 };
            assert!((off.z - deep - 0.07).abs() < most, "{told}, not {deep}");
        }
    }
}

#[test]
fn a_bump_within_two_others_is_no_nose() {
    let cheek = Piece::ball(Bone::Head, Vec3::new(0.03, 0.0, 0.38), Vec3::splat(0.30));
    let within = Piece::ball(Bone::Head, Vec3::Z * 0.42, Vec3::splat(0.08));
    let mut pattern = bare().with([cheek, within]);
    pattern.face.nose = None;
    for (near, surface) in both(&pattern) {
        assert_eq!(surface.named(Place::Nose), None, "near={near}");
    }
}

#[test]
fn a_patch_too_short_to_grow_touches_with_its_skin_alone() {
    static SHORT: Weave = Weave {
        name: "short",
        pile: Some(Pile {
            length: 0.001,
            width: 0.0024,
            curl: 0.7,
            lean: 0.6,
            density: 20_000.0,
            clear: 0.0,
            wool: 0.0,
        }),
        far: true,
        ..*Fabric::SHAGGY.weave()
    };
    let hips = Patch {
        area: Area::Bone(Bone::Hips),
        stuff: Fabric::new(&SHORT).dyed([0.5; 3]),
        edge: Edge::Cut,
    };
    let shaggy = Build::default().pattern(Fabric::SHAGGY.dyed([0.5; 3]));
    for (pattern, furry) in [(shaggy.clone().patched([hips]), false), (shaggy, true)] {
        let surface = Sewn::new(&pattern).surface(true);
        let belly = at_rest(&surface, Place::Belly);
        let ball = Touchable::hull(&[belly + Vec3::Z * 0.10], &[[0; 3]], 0.01);
        let patch = surface.around(Place::Belly, 0.03);
        let pair = patch.and_then(|patch| {
            let still = |thing: &Touchable| thing.pose(Mat4::IDENTITY, &[]);
            still(&patch).zip(still(&ball))
        });
        let met = pair.and_then(|(patch, ball)| touch(&patch, &ball, 1.0, Level::Exact));
        let met = met.unwrap_or_else(|| unreachable!("the belly is out of reach"));
        assert_eq!(met.tips.is_some(), furry, "{:?}", met.tips);
        assert!((met.skin.gap - 0.09).abs() < 0.002, "{}", met.skin.gap);
    }
}
