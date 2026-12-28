use loom_render::Vec3;
use plush_sewn::pattern::{Bone, Build, Piece};
use plush_sewn::{Fabric, Pattern, Place, Sewn, Surface};

use super::places::at_rest;

fn sunk(sunk: f32) -> Pattern {
    let build = Build {
        sunk,
        ..Build::default()
    };
    build.pattern(Fabric::FELT.dyed([0.5; 3]))
}

fn both(toy: &Sewn) -> [Surface; 2] {
    [true, false].map(|near| toy.surface(near))
}

fn faces(surface: &Surface, place: Place) -> [Vec3; 2] {
    let skin = surface.touchable().pose(loom_render::Mat4::IDENTITY, &[]);
    let spot = surface.named(place).and_then(|spot| skin?.at(spot));
    spot.map_or([Vec3::NAN; 2], |spot| [spot.at, spot.faces])
}

#[test]
fn a_belly_or_back_that_the_head_hides_stays_on_its_own_side() {
    std::thread::scope(|scope| {
        for (deep, most) in [(0.65, 0.035), (0.70, 0.03), (0.80, 0.05), (0.90, 0.05)] {
            scope.spawn(move || {
                let toy = Sewn::new(&sunk(deep));
                let surfaces = both(&toy);
                for (place, side) in [(Place::Belly, 1.0), (Place::Back, -1.0)] {
                    let [near, far] = surfaces.each_ref().map(|surface| {
                        let [at, out] = faces(surface, place);
                        let told = format!("{place:?} sunk {deep}: {at} faces {out}");
                        assert!(at.z * side > 0.20 && out.z * side > 0.0, "{told}");
                        assert!(at.x.abs() < 0.05, "{told}");
                        at
                    });
                    let off = near.distance(far) / toy.height();
                    assert!(off < most, "{place:?} sunk {deep}: {off} apart");
                }
            });
        }
    });
}

#[test]
fn a_belly_with_no_skin_ahead_is_not_the_back() {
    let mut pattern = sunk(0.16);
    let apron = Vec3::new(0.0, 0.10, 0.45);
    let front = Piece::ball(Bone::Head, Vec3::ZERO, Vec3::new(1.6, 1.6, 0.9)).blend(0.0);
    let head = Vec3::from(pattern.rig.head);
    pattern.pieces.push(Piece {
        at: apron - head,
        ..front
    });
    for surface in both(&Sewn::new(&pattern)) {
        let at = at_rest(&surface, Place::Belly);
        assert!(at.is_nan(), "a belly at {at}");
        assert!(at_rest(&surface, Place::Back).z < -0.2);
    }
}

fn drawn(toy: &Sewn) -> Vec<[f32; 3]> {
    let meshes = [true, false].into_iter().flat_map(|near| toy.meshes(near));
    let vertices = meshes.flat_map(|mesh| &mesh.vertices);
    vertices.map(|vertex| vertex.at).collect()
}

#[test]
fn a_buried_piece_moves_no_belly_back_or_sole() {
    use Place::{Back, Belly, LeftSole, RightSole};
    let plain = sunk(0.16);
    let head = Vec3::from(plain.rig.head);
    let shin = -Vec3::from(plain.rig.ankle) * 0.8;
    let ball = |bone, at| Piece::ball(bone, at, Vec3::splat(0.04)).blend(0.0);
    let bar = Piece::bar(Bone::Hips, head, Vec3::Y * 0.1, [0.02; 2]).blend(0.0);
    let was = Sewn::new(&plain);
    for (name, piece) in [
        ("a ball in the head", ball(Bone::Hips, head)),
        ("a bar in the head", bar),
        ("a ball in the shin", ball(Bone::Foot, shin)),
    ] {
        let now = Sewn::new(&plain.clone().with([piece]));
        assert!(drawn(&was) == drawn(&now), "{name} is drawn");
        for (was, now) in both(&was).iter().zip(&both(&now)) {
            for place in [Belly, Back, LeftSole, RightSole] {
                let off = at_rest(was, place).distance(at_rest(now, place));
                assert!(off < 1e-3, "{name}: {place:?} moved by {off}");
            }
        }
    }
}

#[test]
fn a_torso_with_a_twin_just_inside_it_still_sets_the_belly() {
    let plain = sunk(0.16);
    let torso = plain.pieces.iter().find(|piece| piece.bone == Bone::Hips);
    let at = torso.map_or(Vec3::NAN, |torso| torso.at);
    let inner = Piece::ball(Bone::Hips, at, Build::default().torso - 0.006).blend(0.0);
    let button = Vec3::new(0.0, 0.0, 0.29);
    let button = Piece::ball(Bone::Hips, button, Vec3::splat(0.08)).blend(0.0);
    let [with, without] = [vec![inner, button], vec![button]]
        .map(|pieces| both(&Sewn::new(&plain.clone().with(pieces))));
    for (with, without) in with.iter().zip(&without) {
        let [a, b] = [with, without].map(|surface| at_rest(surface, Place::Belly));
        assert!(a.distance(b) < 2e-3, "{a} is not {b}");
    }
}
