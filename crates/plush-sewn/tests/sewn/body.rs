use loom_render::Vec3;
use plush_loom::Expression;
use plush_sewn::pattern::Build;
use plush_sewn::toy::seated;
use plush_sewn::{Fabric, Garment, Outfit, Pattern, Prop, Sewn, Stuff};

use super::solid::{Solid, away};
use super::{idle, plain, slim};
use crate::{outfits, toys};

#[test]
fn every_body_is_one_closed_surface_close_by_and_far_away() {
    for (name, pattern) in toys::all().into_iter().chain(slim::builds()) {
        let toy = Sewn::new(&pattern);
        let rig = pattern.rig;
        let elbow = rig.shoulder[0] + rig.upper_arm;
        let bodies = [true, false].map(|near| {
            let pieces = Solid::of(toy.meshes(near), |_| true).pieces();
            let body = pieces.first().cloned().unwrap_or_default();
            assert!(body.tris.len() > 500, "{name} {near}");
            assert_eq!(body.open_edges(), 0, "{name} near={near}");
            let (low, high) = body.box_of();
            assert!(
                low.y < 0.1 * toy.height() && high.y > 0.75 * toy.height(),
                "{name} near={near}: {low} to {high}"
            );
            assert!(
                low.x < -elbow && high.x > elbow,
                "{name} near={near} has lost an arm: {low} to {high}"
            );
            body
        });
        let off = slim::apart(&bodies[0], &bodies[1]) / toy.height();
        assert!(off < 0.03, "{name}: near and far are {off} apart");
    }
}

#[test]
fn nothing_floats_off_a_body_or_its_face() {
    for (name, pattern) in toys::all() {
        let toy = Sewn::new(&pattern);
        let looks = [Expression::Neutral, Expression::Happy, Expression::Strain];
        let mut poses = vec![idle(), seated(&pattern.shape(), &idle(), 0.0)];
        poses.push(plush_loom::portrait_pose(Expression::Focused));
        for (pose, expression) in poses.iter().zip(looks) {
            let look = plush_loom::Look {
                face: expression.face(),
                ..plain()
            };
            let palette = toy.palette(pose, &look);
            let all = Solid::of(toy.meshes(true), |_| true)
                .posed(&palette)
                .pieces();
            let Some((body, rest)) = all.split_first() else {
                continue;
            };
            for piece in rest {
                let root = piece.at.first().copied().unwrap_or_default();
                let near = |tri: &[Vec3; 3]| tri[0].distance(root) < 0.45;
                let tris = body.tris.iter().map(|tri| body.corners(tri));
                let close: Vec<_> = tris.filter(near).collect();
                let most = 0.03 * toy.height();
                let mut some = piece.tris.iter().flat_map(|tri| {
                    let [a, b, _] = piece.corners(tri);
                    [0.0, 0.25, 0.5, 0.75].map(|t| a.lerp(b, t))
                });
                assert!(
                    some.any(|p| close.iter().any(|tri| away(p, *tri) < most)),
                    "{name} {expression:?}: a piece is over {most} off at {:?}",
                    piece.at.first()
                );
            }
        }
    }
}

#[test]
fn the_same_input_gives_the_same_bytes() {
    for ((_, pattern), (_, outfit)) in toys::all().into_iter().zip(outfits::all()) {
        let [one, two] = [0, 1].map(|_| Sewn::dressed(&pattern, &outfit));
        assert_eq!(one.meshes(true), two.meshes(true));
        assert_eq!(one.meshes(false), two.meshes(false));
        let pose = idle();
        assert_eq!(one.palette(&pose, &plain()), two.palette(&pose, &plain()));
    }
}

#[test]
fn a_dressed_toy_keeps_within_its_budget() {
    for (name, pattern) in toys::all() {
        for (wears, outfit) in outfits::all() {
            let toy = Sewn::dressed(&pattern, &outfit);
            let count = |near| {
                let meshes = toy.meshes(near).iter();
                meshes.map(plush_sewn::SewnMesh::triangles).sum::<usize>()
            };
            assert!(count(true) <= 25_000, "{name} {wears}: {}", count(true));
            assert!(count(false) < 6_500, "{name} {wears}: {}", count(false));
            let draws = toy.meshes(false).len();
            assert!(draws <= 3, "{name} {wears}: {draws} far meshes");
            let most = toy.palette(&idle(), &plain()).len();
            assert!(most <= 256, "{name} {wears}: {most} joints");
        }
    }
}

pub fn everything(torn: f32) -> Outfit {
    let felt = Fabric::FELT.dyed([0.5; 3]);
    let cuts: [fn(Stuff) -> Garment; 12] = [
        Garment::tunic,
        Garment::trousers,
        Garment::boots,
        Garment::gloves,
        Garment::robe,
        Garment::skirt,
        Garment::breastplate,
        Garment::coat,
        Garment::belt,
        Garment::hood,
        Garment::helm,
        Garment::cape,
    ];
    let props = [
        Prop::pauldrons,
        Prop::kite_shield,
        Prop::round_shield,
        Prop::tall_hat,
    ];
    let worn = cuts.map(|cut| cut(felt).trimmed(felt).torn(torn));
    let worn = worn.into_iter().fold(Outfit::default(), Outfit::with);
    let borne = props.map(|prop| prop(felt, felt));
    borne.into_iter().fold(worn, Outfit::bearing)
}

fn small() -> Pattern {
    let usual = Build::default();
    let build = Build {
        head: usual.head * 0.1,
        torso: usual.torso * 0.1,
        arm: usual.arm.map(|size| size * 0.1),
        leg: usual.leg.map(|size| size * 0.1),
        foot: usual.foot * 0.1,
        ..usual
    };
    build.pattern(Fabric::FELT.dyed([0.5; 3]))
}

#[test]
fn a_toy_wearing_and_holding_everything_keeps_within_its_budget() {
    std::thread::scope(|scope| {
        for (name, pattern) in toys::all().into_iter().chain([("small", small())]) {
            scope.spawn(move || {
                for torn in [0.0, 1.0] {
                    let toy = Sewn::dressed(&pattern, &everything(torn));
                    let meshes = toy.meshes(true).iter();
                    let count: usize = meshes.map(plush_sewn::SewnMesh::triangles).sum();
                    assert!(count <= 25_000, "{name} torn {torn}: {count}");
                }
            });
        }
    });
}
