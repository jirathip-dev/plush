use loom_render::{Level, Mat4, Touch, Touchable, Vec3, touch};
use plush_sewn::pattern::{Area, Bone, Build, Ears, Edge, Form, Human, Patch, Piece};
use plush_sewn::stuff::{Pile, Weave};
use plush_sewn::{Fabric, Pattern, Place, Sewn, Surface};

use super::places::at_rest;

const FELT: Fabric = Fabric::FELT;
const LEVELS: [bool; 2] = [true, false];

fn bare() -> Pattern {
    Build::default().pattern(FELT.dyed([0.5; 3]))
}

fn both(pattern: &Pattern) -> [(bool, Surface); 2] {
    let toy = Sewn::new(pattern);
    LEVELS.map(|near| (near, toy.surface(near)))
}

fn one_sided(mut pattern: Pattern, bone: Bone) -> Pattern {
    let own = pattern
        .pieces
        .iter_mut()
        .filter(|piece| piece.bone == bone && piece.at.x >= 0.0);
    own.filter(|piece| piece.pair)
        .for_each(|piece| piece.pair = false);
    pattern
}

fn only(surface: &Surface, has: Place, lacks: Place, told: &str) {
    assert!(surface.named(has).is_some(), "{told}: no {has:?}");
    assert_eq!(surface.named(lacks), None, "{told}: a phantom {lacks:?}");
}

#[test]
fn a_limb_sewn_on_one_side_alone_names_no_place_on_the_other() {
    use Place::{LeftEar, LeftPalm, LeftSole, RightEar, RightPalm, RightSole};
    let eared = bare().ears(&Ears::default());
    let person = bare().human(&Human::default());
    for (pattern, bone, has, lacks) in [
        (&eared, Bone::Foot, RightSole, LeftSole),
        (&eared, Bone::Fore, RightPalm, LeftPalm),
        (&eared, Bone::Ear, RightEar, LeftEar),
        (&person, Bone::Head, RightEar, LeftEar),
    ] {
        let surfaces = both(&one_sided(pattern.clone(), bone));
        for ((near, surface), (_, whole)) in surfaces.iter().zip(&both(pattern)) {
            let told = format!("{bone:?} near={near}");
            only(surface, has, lacks, &told);
            assert!(whole.named(lacks).is_some(), "{told}: never there");
            assert_eq!(surface.names().count() + 1, whole.names().count(), "{told}");
            let off = at_rest(surface, has).distance(at_rest(whole, has));
            assert!(off < 0.02, "{told}: moved by {off}");
        }
    }
}

#[test]
fn an_ear_on_the_left_of_the_head_alone_is_the_left_one() {
    let mut ear = Piece::ball(Bone::Head, Vec3::new(-0.42, 0.0, 0.0), Vec3::splat(0.16));
    ear.pair = false;
    for (near, surface) in both(&bare().with([ear])) {
        only(
            &surface,
            Place::LeftEar,
            Place::RightEar,
            &format!("{near}"),
        );
        let head = Vec3::from(bare().rig.hips) + Vec3::from(bare().rig.head);
        let off = at_rest(&surface, Place::LeftEar).distance(head - Vec3::X * 0.50);
        assert!(off < 0.02, "near={near}: {off}");
    }
}

#[test]
fn ears_of_two_lengths_are_each_named_at_their_own_tip() {
    let up = |long: f32| Piece::bar(Bone::Ear, Vec3::ZERO, Vec3::Y * long, [0.07; 2]);
    let mut long = up(0.50);
    long.pair = false;
    let pattern = bare().with([up(0.20), long]);
    let root = Vec3::from(pattern.rig.hips) + Vec3::from(pattern.rig.head) + pattern.ear;
    for (near, surface) in both(&pattern) {
        for (place, high) in [(Place::RightEar, 0.57), (Place::LeftEar, 0.27)] {
            let at = at_rest(&surface, place).y - root.y;
            let most = if near { 0.02 } else { 0.04 };
            assert!((at - high).abs() < most, "{place:?} near={near}: {at}");
        }
    }
}

#[test]
fn a_flattened_tail_is_named_where_its_last_segment_ends() {
    let back = Piece::bar(Bone::Tail, Vec3::ZERO, Vec3::NEG_Z * 0.8, [0.10; 2]).flat(0.5);
    let up = Piece::bar(Bone::Tail, Vec3::NEG_Z * 0.4, Vec3::Y * 0.32, [0.10, 0.10]);
    let slanted = Piece::bar(Bone::Tail, Vec3::ZERO, Vec3::Y * 0.4, [0.10; 2])
        .turned(Vec3::new(-90.0, 0.0, 0.0));
    let thin = back.flat(0.25);
    for (name, pieces, tip) in [
        ("bent", vec![back, up], Vec3::new(0.0, 0.42, -0.40)),
        ("straight", vec![back], Vec3::new(0.0, 0.0, -0.45)),
        ("thin", vec![thin], Vec3::new(0.0, 0.0, -0.225)),
        ("turned", vec![slanted], Vec3::new(0.0, 0.0, -0.50)),
    ] {
        let pattern = bare().with(pieces);
        let root = Vec3::from(pattern.rig.hips) + Vec3::from(pattern.rig.tail_root);
        for (near, surface) in both(&pattern) {
            let off = at_rest(&surface, Place::TailTip) - root - tip;
            assert!(off.length() < 0.05, "{name} near={near}: {off} off the tip");
        }
    }
}

#[test]
fn a_piece_that_cannot_be_seen_is_no_ear_and_no_tail() {
    use Place::{LeftEar, RightEar, TailTip};
    let tin = Fabric::TIN.dyed([0.2; 3]);
    let ball = |bone, at: [f32; 3], size: f32| Piece::ball(bone, at.into(), Vec3::splat(size));
    let sunk = ball(Bone::Head, [0.34, 0.0, 0.0], 0.04);
    let topped = ball(Bone::Head, [0.38, -0.10, 0.0], 0.10).loose(tin);
    let block = Form::Block {
        size: Vec3::splat(0.04),
        round: 0.01,
    };
    let hidden = [
        (
            "a stuffed block in the head",
            Piece::new(Bone::Head, sunk.at, block),
        ),
        ("a loose ball in the head", sunk.loose(tin)),
        ("a stuffed ball in the head", sunk),
        ("a loose ball too low to be drawn", topped),
        (
            "an ear in the head",
            ball(Bone::Ear, [-0.2, -0.2, 0.0], 0.04),
        ),
        (
            "a tail in the body",
            ball(Bone::Tail, [0.0, 0.0, 0.2], 0.04),
        ),
    ];
    let plain = Sewn::new(&bare());
    for (name, piece) in hidden {
        let toy = Sewn::new(&bare().with([piece]));
        for near in LEVELS {
            if piece.loose {
                assert_eq!(toy.meshes(near), plain.meshes(near), "{name} is drawn");
            }
            let surface = toy.surface(near);
            for place in [LeftEar, RightEar, TailTip] {
                assert_eq!(surface.named(place), None, "{name} near={near}: {place:?}");
            }
        }
    }
    let proud = ball(Bone::Head, [0.42, 0.0, 0.0], 0.16);
    for ear in [proud, proud.loose(tin)] {
        for (near, surface) in both(&bare().with([sunk, ear])) {
            for place in [LeftEar, RightEar] {
                let out = at_rest(&surface, place).x.abs();
                assert!((out - 0.50).abs() < 0.02, "near={near} {place:?}: {out}");
            }
        }
    }
}

#[test]
fn an_ear_that_shows_only_ahead_is_named_there_and_not_on_the_head() {
    let size = Vec3::new(0.04, 0.06, 0.60);
    let at = Vec3::new(0.34, 0.0, 0.15);
    let long = Piece::new(Bone::Head, at, Form::Block { size, round: 0.02 });
    let pattern = bare().with([long]);
    let head = Vec3::from(pattern.rig.hips) + Vec3::from(pattern.rig.head);
    let end = head + Vec3::new(0.34, 0.0, 0.45);
    for (near, surface) in both(&pattern) {
        let off = at_rest(&surface, Place::RightEar).distance(end);
        assert!(off < 0.02, "near={near}: {off} off the ear");
    }
}

const BALD: Weave = Weave {
    name: "bald",
    pile: Some(Pile {
        length: 0.04,
        width: 0.0024,
        curl: 0.7,
        lean: 0.6,
        density: 0.0,
        clear: 0.0,
        wool: 0.0,
    }),
    far: true,
    ..*FELT.weave()
};
const SMOOTH: Weave = Weave {
    name: "bald",
    pile: None,
    ..BALD
};

fn met(pattern: &Pattern, near: bool) -> Touch {
    let surface = Sewn::new(pattern).surface(near);
    let belly = at_rest(&surface, Place::Belly);
    let ball = Touchable::hull(&[belly + Vec3::Z * 0.10], &[[0; 3]], 0.01);
    let ball = ball.pose(Mat4::IDENTITY, &[]);
    let patch = surface.around(Place::Belly, 0.05);
    let patch = patch.and_then(|patch| patch.pose(Mat4::IDENTITY, &[]));
    let met = patch.zip(ball);
    let met = met.and_then(|(patch, ball)| touch(&patch, &ball, 1.0, Level::Exact));
    met.unwrap_or_else(|| unreachable!("the belly is out of reach"))
}

#[test]
fn cloth_that_grows_no_fibres_touches_with_its_skin_alone() {
    static CLOTHS: [Weave; 2] = [BALD, SMOOTH];
    let [bald, smooth] = CLOTHS.each_ref().map(|weave| {
        let own = Build::default().pattern(Fabric::new(weave).dyed([0.5; 3]));
        let furry = Patch {
            area: Area::Bone(Bone::Hips),
            stuff: Fabric::SHAGGY.dyed([0.5; 3]),
            edge: Edge::Cut,
        };
        [own.clone(), own.patched([furry])]
    });
    for near in LEVELS {
        let [none, some] = bald.each_ref().map(|pattern| met(pattern, near));
        assert_eq!(none.tips, None, "near={near}: a phantom pile");
        assert!((none.skin.gap - 0.09).abs() < 0.002, "{}", none.skin.gap);
        let right = met(&smooth[1], near);
        assert_eq!(some, right, "near={near}: the bald cloth sets the pile");
        assert_eq!(some.tips.is_some(), near, "only close by has it a pile");
    }
}
