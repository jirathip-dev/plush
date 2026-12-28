use loom_render::{Level, Mat4, Posed, Touchable, Vec3, touch};
use plush_sewn::pattern::{Bone, Build, Ears, Form, Human, Piece, Snout, Tail};
use plush_sewn::{Fabric, Outfit, Pattern, Place, Prop, Sewn, Surface};

use super::places::{at_rest, plush};

fn bare() -> Pattern {
    Build::default().pattern(Fabric::FELT.dyed([0.5; 3]))
}

fn both(pattern: &Pattern) -> [(bool, Surface); 2] {
    let toy = Sewn::new(pattern);
    [true, false].map(|near| (near, toy.surface(near)))
}

fn turned(piece: &Piece, v: Vec3) -> Vec3 {
    let [x, y, z] = piece.turn.to_array().map(f32::to_radians);
    let turn = Mat4::from_rotation_x(x) * Mat4::from_rotation_y(y) * Mat4::from_rotation_z(z);
    turn.transform_vector3(v)
}

fn tip_and_bend(pattern: &Pattern, bone: Bone) -> [Vec3; 2] {
    let bars = pattern.pieces.iter().filter(|piece| piece.bone == bone);
    let mut bars = bars.filter_map(|piece| match piece.form {
        Form::Bar { to, .. } => Some([piece.at + turned(piece, to), piece.at]),
        _ => None,
    });
    let rig = &pattern.rig;
    let root = match bone {
        Bone::Ear => Vec3::from(rig.head) + pattern.ear,
        _ => Vec3::from(rig.tail_root),
    };
    let ends = bars.next_back().unwrap_or([Vec3::NAN; 2]);
    ends.map(|end| Vec3::from(rig.hips) + root + end)
}

#[test]
fn the_smallest_patch_holds_its_own_place() {
    let toy = plush(&Build::default(), Snout::default(), 0.21, 0.13);
    for (near, surface) in both(&toy) {
        for (name, spot) in surface.names() {
            for radius in [1e-6, 0.005, 0.02, 0.1] {
                let patch = surface.around(name, radius);
                let own = patch.and_then(|patch| patch.named(name));
                assert_eq!(own, Some(spot), "{name} near={near} within {radius}");
            }
            for radius in [0.0, -1.0, f32::NAN] {
                assert!(surface.around(name, radius).is_none(), "{name} {radius}");
            }
        }
    }
}

#[test]
fn a_patch_has_all_the_skin_within_its_radius_and_little_beyond() {
    let radius = 0.05;
    for (near, surface) in both(&bare()) {
        let at = at_rest(&surface, Place::Belly);
        let [patch, whole] = [
            surface.around(Place::Belly, radius),
            Some(surface.touchable()),
        ]
        .map(|skin| skin.and_then(|skin| skin.pose(Mat4::IDENTITY, &[])));
        let (Some(patch), Some(whole)) = (patch, whole) else {
            unreachable!("no belly near={near}")
        };
        for i in 0..24_u8 {
            let (up, aside) = (f32::from(i) * 0.7).sin_cos();
            let near_by = at + Vec3::new(aside, up, 0.0) * (radius * 0.9);
            let on = whole.nearest(near_by).and_then(|spot| whole.at(spot));
            let on = on.map_or(Vec3::NAN, |spot| spot.at);
            let own = patch.nearest(on).and_then(|spot| patch.at(spot));
            let off = own.map_or(f32::NAN, |spot| spot.at.distance(on));
            assert!(on.distance(at) > radius || off < 1e-5, "{near} {i}: {off}");
        }
    }
}

fn gap(skin: Option<&Posed>, at: Vec3) -> Option<f32> {
    let ball = Touchable::hull(&[at], &[[0; 3]], 0.01).pose(Mat4::IDENTITY, &[])?;
    Some(touch(skin?, &ball, 5.0, Level::Exact)?.skin.gap)
}

fn still(skin: &Touchable) -> Option<Posed> {
    skin.pose(Mat4::IDENTITY, &[])
}

#[test]
fn what_only_meets_a_shield_does_not_meet_the_palm_behind_it() {
    let tin = Fabric::TIN.dyed([0.5; 3]);
    let pattern = plush(&Build::default(), Snout::default(), 0.21, 0.13);
    let free = Sewn::new(&pattern);
    let shields = [Prop::kite_shield(tin, tin), Prop::round_shield(tin, tin)];
    for toy in shields.map(|shield| Sewn::dressed(&pattern, &Outfit::default().bearing(shield))) {
        for near in [true, false] {
            let surface = toy.surface(near);
            let [whole, open] = [&surface, &free.surface(near)].map(|of| still(&of.touchable()));
            let radius = 0.15 * toy.height();
            let palm = at_rest(&surface, Place::LeftPalm);
            let patch = surface.around(Place::LeftPalm, radius);
            let patch = patch.and_then(|patch| still(&patch));
            let all = toy.meshes(near).iter().flat_map(|mesh| &mesh.vertices);
            let close = all
                .map(|vertex| Vec3::from(vertex.at))
                .filter(|at| at.distance(palm) < radius);
            let on_shield =
                close.filter(|at| gap(open.as_ref(), *at).is_some_and(|gap| gap > 0.05));
            let on_shield: Vec<Vec3> = on_shield.collect();
            assert!(!on_shield.is_empty(), "near={near}: this looks at nothing");
            for at in on_shield {
                let [whole, palm] = [&whole, &patch].map(|skin| gap(skin.as_ref(), at));
                assert!(whole.is_some_and(|gap| gap <= 0.0), "{near}: {whole:?}");
                assert!(palm.is_some_and(|gap| gap > 0.045), "{near}: {palm:?}");
            }
        }
    }
}

#[test]
fn a_toy_without_a_limb_lacks_its_place() {
    use Place::{Belly, LeftCheek, LeftPalm, LeftSole, RightCheek, RightPalm, RightSole};
    let without: [(&[Bone], &[Place]); 5] = [
        (&[Bone::Foot], &[LeftSole, RightSole]),
        (&[Bone::Leg, Bone::Shin, Bone::Foot], &[LeftSole, RightSole]),
        (&[Bone::Fore], &[LeftPalm, RightPalm]),
        (&[Bone::Arm, Bone::Fore], &[LeftPalm, RightPalm]),
        (&[Bone::Head], &[LeftCheek, RightCheek, Place::Nose]),
    ];
    for (bones, lacks) in without {
        let mut pattern = bare();
        pattern.pieces.retain(|piece| !bones.contains(&piece.bone));
        for (near, surface) in both(&pattern) {
            for place in lacks {
                assert_eq!(surface.named(place), None, "{bones:?} {near} {place:?}");
            }
            assert!(surface.named(Belly).is_some());
            let feet = surface.named(LeftSole).is_some();
            assert_eq!(feet, !lacks.contains(&LeftSole), "{bones:?} {near}");
        }
    }
}

#[test]
fn a_person_has_a_nose_however_low_or_high_it_sits() {
    for drop in [-0.40, -0.30, 0.0, 0.20, 0.30, 0.40] {
        let human = Human {
            drop,
            ..Human::default()
        };
        let pattern = bare().human(&human);
        let head = Vec3::from(pattern.rig.hips) + Vec3::from(pattern.rig.head);
        let nose = pattern.pieces.iter().rev().nth(2);
        let nose = nose.map_or(Vec3::NAN, |nose| head + nose.at);
        for (near, surface) in both(&pattern) {
            let at = at_rest(&surface, Place::Nose);
            let off = at - nose;
            assert!(
                off.truncate().length() < 0.01 && (0.02..0.08).contains(&off.z),
                "drop {drop} near={near}: {off}"
            );
        }
    }
}

#[test]
fn a_bump_that_is_no_nose_is_not_named_one() {
    let crown = Piece::ball(Bone::Head, Vec3::Y * 0.35, Vec3::splat(0.12));
    let within = Piece::ball(Bone::Head, Vec3::new(0.0, -0.20, 0.18), Vec3::splat(0.10));
    let mut pattern = bare().with([crown, within]);
    pattern.face.nose = None;
    for (near, surface) in both(&pattern) {
        assert_eq!(surface.named(Place::Nose), None, "near={near}");
    }
}

#[test]
fn a_folded_ear_is_named_at_its_tip_and_not_at_the_bend() {
    for fold in [90.0, 150.0, 175.0] {
        for point in [0.0, 0.6] {
            let pattern = bare().ears(&Ears {
                size: Vec3::new(0.16, 0.50, 0.10),
                fold,
                point,
                ..Ears::default()
            });
            let [tip, bend] = tip_and_bend(&pattern, Bone::Ear);
            for (near, surface) in both(&pattern) {
                let at = at_rest(&surface, Place::RightEar);
                let told = format!("fold {fold} point {point} near={near}: {at} for {tip}");
                assert!(at.distance(tip) < 0.10, "{told}");
                assert!(at.distance(tip) < at.distance(bend), "{told}");
                let left = at_rest(&surface, Place::LeftEar);
                let off = left.distance(at * Vec3::new(-1.0, 1.0, 1.0));
                assert!(off < 0.02, "{told}: {left} on the left");
            }
        }
    }
}

#[test]
fn a_curled_tail_is_named_at_its_tip_and_not_at_the_bend() {
    for curl in [-240.0, -120.0, 20.0, 120.0, 160.0, 360.0] {
        let pattern = bare().tail(&curled(curl));
        let [tip, bend] = tip_and_bend(&pattern, Bone::Tail);
        for (near, surface) in both(&pattern) {
            let at = at_rest(&surface, Place::TailTip);
            let (off, most) = (at.distance(tip), if near { 0.055 } else { 0.08 });
            let told = format!("curl {curl} near={near}: {off} off the tip");
            assert!(off < most && off < at.distance(bend), "{told}");
        }
    }
}

fn curled(curl: f32) -> Tail {
    Tail {
        length: 0.60,
        round: [0.05, 0.04, 0.03],
        curl,
        ..Tail::default()
    }
}

#[test]
fn a_tip_that_no_clear_way_leads_out_of_is_the_skin_beside_it() {
    let thin = Ears {
        size: Vec3::new(0.20, 0.30, 0.06),
        point: 0.8,
        ..Ears::default()
    };
    let folded = Ears {
        fold: 150.0,
        ..thin
    };
    let ears = [thin, folded].map(|ears| (bare().ears(&ears), Bone::Ear, 0.07));
    let tails = [-280.0, 240.0, 280.0];
    let tails = tails.map(|curl| (bare().tail(&curled(curl)), Bone::Tail, 0.20));
    for (pattern, bone, most) in ears.into_iter().chain(tails) {
        let place = if bone == Bone::Ear {
            Place::RightEar
        } else {
            Place::TailTip
        };
        let [tip, _] = tip_and_bend(&pattern, bone);
        for (near, surface) in both(&pattern) {
            let off = at_rest(&surface, place).distance(tip);
            assert!(off < most, "{place:?} near={near}: {off} off the tip");
        }
    }
}
