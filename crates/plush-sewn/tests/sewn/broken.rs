use loom_render::{Mat4, Vec2, Vec3, Vertex};
use plush_loom::Expression;
use plush_sewn::pattern::{Bone, Build, Ears, FaceMarks, Form, Piece};
use plush_sewn::{Fabric, Outfit, Pattern, Sewn};

use super::{idle, plain};
use crate::toys;

fn unfinished(pattern: &Pattern) -> usize {
    let toy = Sewn::dressed(pattern, &Outfit::default());
    let finite = |v: &&Vertex| v.at.iter().chain(&v.normal).all(|x| x.is_finite());
    let count = |near| {
        let vertices = toy.meshes(near).iter().flat_map(|mesh| &mesh.vertices);
        vertices.filter(|v| !finite(v)).count()
    };
    count(true) + count(false)
}

#[test]
fn a_broken_pattern_still_gives_finite_meshes() {
    let Some((_, mut pattern)) = toys::all().pop() else {
        return;
    };
    if let Some(piece) = pattern.pieces.first_mut() {
        piece.at.x = f32::NAN;
    }
    pattern.wing_out = f32::INFINITY;
    pattern.weight = f32::NAN;
    assert_eq!(unfinished(&pattern), 0);
}

/// `whole` with each of its numbers in turn not finite.
pub fn broken(whole: Piece) -> Vec<Piece> {
    let size = Vec3::splat(0.2);
    let (to, round) = (Vec3::Y * 0.2, 0.05);
    [f32::NAN, f32::INFINITY]
        .into_iter()
        .flat_map(|bad| {
            let forms = [
                Form::Ball(size.with_x(bad)),
                Form::Ball(size.with_y(bad)),
                Form::Ball(size.with_z(bad)),
                Form::Block {
                    size: size.with_y(bad),
                    round,
                },
                Form::Block { size, round: bad },
                Form::Bar {
                    to: to.with_x(bad),
                    from: round,
                    end: round,
                },
                Form::Bar {
                    to,
                    from: bad,
                    end: round,
                },
                Form::Bar {
                    to,
                    from: round,
                    end: bad,
                },
                Form::Pin {
                    to: to.with_z(bad),
                    from: round,
                    end: round,
                },
                Form::Pin {
                    to,
                    from: round,
                    end: bad,
                },
            ];
            let at = whole.at.with_x(bad);
            let mut all = vec![
                Piece { at, ..whole },
                whole.turned(Vec3::Z * bad),
                whole.flat(bad),
                whole.blend(bad),
            ];
            all.extend(forms.map(|form| Piece { form, ..whole }));
            all
        })
        .collect()
}

#[test]
fn a_piece_with_a_number_that_is_not_finite_is_left_out() {
    let stuff = Fabric::FELT.dyed([0.5; 3]);
    let bare = Build::default().pattern(stuff);
    let body = Sewn::new(&bare);
    let at = Vec3::new(0.0, 0.3, 0.3);
    let ball = Piece::ball(Bone::Hips, at, Vec3::splat(0.2));
    for whole in [ball, ball.loose(stuff)] {
        let toy = Sewn::new(&bare.clone().with([whole]));
        assert!(toy.meshes(true) != body.meshes(true), "{whole:?}");
        for piece in broken(whole) {
            let toy = Sewn::new(&bare.clone().with([piece]));
            for near in [true, false] {
                assert!(toy.meshes(near) == body.meshes(near), "{piece:?}");
            }
        }
    }
}

#[test]
fn a_broken_head_still_gives_finite_meshes() {
    let pattern = Build::default().pattern(Fabric::FELT.dyed([0.5; 3]));
    let head = pattern.pieces.iter().position(|p| p.bone == Bone::Head);
    let Some((slot, whole)) = head.and_then(|i| Some((i, *pattern.pieces.get(i)?))) else {
        return;
    };
    for piece in broken(whole) {
        let mut pattern = pattern.clone();
        pattern.pieces.splice(slot..=slot, [piece]);
        assert_eq!(unfinished(&pattern), 0, "{piece:?}");
    }
}

type Spoil = fn(&mut FaceMarks, f32);

const SIZES: [(&str, Spoil); 9] = [
    ("eye size", |face, bad| face.eye.size = bad),
    ("eye backing", |face, bad| {
        face.eye.backing = Some((Fabric::FELT.dyed([0.5; 3]), bad));
    }),
    ("nose size", |face, bad| {
        face.nose
            .iter_mut()
            .for_each(|own| own.size = Vec3::splat(bad));
    }),
    ("nose depth", |face, bad| {
        face.nose.iter_mut().for_each(|own| own.size.z = bad);
    }),
    ("brow length", |face, bad| {
        face.brow.iter_mut().for_each(|own| own.length = bad);
    }),
    ("brow thickness", |face, bad| {
        face.brow.iter_mut().for_each(|own| own.thick = bad);
    }),
    ("mouth width", |face, bad| {
        face.mouth.iter_mut().for_each(|own| own.width = bad);
    }),
    ("mouth thread", |face, bad| {
        face.mouth.iter_mut().for_each(|own| own.thread = bad);
    }),
    ("blush size", |face, bad| {
        face.blush
            .iter_mut()
            .for_each(|own| own.size = Vec2::splat(bad));
    }),
];

const PLACES: [(&str, Spoil); 9] = [
    ("eye place", |face, bad| face.eye.at.x = bad),
    ("nose place", |face, bad| {
        face.nose.iter_mut().for_each(|own| own.at.y = bad);
    }),
    ("brow place", |face, bad| {
        face.brow.iter_mut().for_each(|own| own.at.x = bad);
    }),
    ("brow arch", |face, bad| {
        face.brow.iter_mut().for_each(|own| own.arch = bad);
    }),
    ("mouth place", |face, bad| {
        face.mouth.iter_mut().for_each(|own| own.at.y = bad);
    }),
    ("mouth smile", |face, bad| {
        face.mouth.iter_mut().for_each(|own| own.smile = bad);
    }),
    ("mouth opening", |face, bad| {
        face.mouth.iter_mut().for_each(|own| own.open = bad);
    }),
    ("mouth cleft", |face, bad| {
        face.mouth.iter_mut().for_each(|own| own.cleft = bad);
    }),
    ("blush place", |face, bad| {
        face.blush.iter_mut().for_each(|own| own.at.x = bad);
    }),
];

#[test]
fn a_broken_face_still_gives_finite_meshes_and_joints() {
    let whole = Build::default().pattern(Fabric::FELT.dyed([0.5; 3]));
    let bad = [f32::NAN, f32::INFINITY, 0.0, -1.0, 1e-40];
    let sizes = SIZES.iter().flat_map(|own| bad.map(|bad| (own, bad)));
    let odd = [f32::NAN, f32::INFINITY];
    let places = PLACES.iter().flat_map(|own| odd.map(|bad| (own, bad)));
    for ((what, spoil), bad) in sizes.chain(places) {
        let mut pattern = whole.clone();
        spoil(&mut pattern.face, bad);
        assert_eq!(unfinished(&pattern), 0, "{what} {bad}");
        let look = plush_loom::Look {
            face: Expression::Happy.face(),
            ..plain()
        };
        let palette = Sewn::new(&pattern).palette(&idle(), &look);
        assert!(palette.iter().all(Mat4::is_finite), "{what} {bad}");
    }
}

type Uproot = fn(&mut Pattern, f32);

#[test]
fn a_broken_root_still_gives_finite_meshes_and_joints() {
    let spoils: [(&str, Uproot); 5] = [
        ("ear", |own, bad| own.ear.y = bad),
        ("jaw", |own, bad| own.jaw.z = bad),
        ("wing", |own, bad| own.wing.x = bad),
        ("wing fold", |own, bad| own.wing_fold = bad),
        ("wing stand-off", |own, bad| own.wing_out = bad),
    ];
    let Some((_, whole)) = toys::all().into_iter().find(|(name, _)| *name == "winged") else {
        return;
    };
    let whole = whole.ears(&Ears::default());
    for (what, spoil) in spoils {
        for bad in [f32::NAN, f32::INFINITY] {
            let mut pattern = whole.clone();
            spoil(&mut pattern, bad);
            let head = pattern.shape().head;
            assert!(
                head.top.is_finite() && head.ear.at.is_finite(),
                "{what} {bad}"
            );
            assert_eq!(unfinished(&pattern), 0, "{what} {bad}");
            let palette = Sewn::new(&pattern).palette(&idle(), &plain());
            assert!(palette.iter().all(Mat4::is_finite), "{what} {bad}");
        }
    }
}
