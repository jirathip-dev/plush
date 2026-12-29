use super::*;
use crate::pattern::Build;
use crate::stuff::Fabric;

#[cfg(not(target_family = "wasm"))]
mod property_field;

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-5
}

fn ball(bone: Bone, at: Vec3, wide: f32) -> Piece {
    Piece {
        pair: false,
        ..Piece::ball(bone, at, Vec3::splat(wide)).blend(0.0)
    }
}

fn field(pieces: &[Piece]) -> Field {
    let solid = |piece: &Piece| Solid::new(*piece, placed(piece));
    let solids: Vec<Solid> = pieces.iter().map(solid).collect();
    let on = |bone| (bone, Mat4::from_translation(Vec3::Y * 0.1));
    Field {
        parts: parts(&solids),
        solids,
        frames: Bone::ALL.map(on).to_vec(),
        unit: 1.0,
    }
}

fn loose(piece: Piece) -> Piece {
    piece.loose(Fabric::FELT.dyed([0.5; 3]))
}

#[test]
fn two_distances_join_with_a_fillet_as_wide_as_the_blend() {
    assert!(close(joined(0.3, 0.3, 0.1), 0.275));
    assert!(close(joined(0.25, 0.3, 0.1), 0.243_75));
    assert!(close(joined(0.3, 0.25, 0.1), 0.243_75));
    assert!(close(joined(0.1, 0.4, 0.1), 0.1));
    assert!(close(joined(0.3, 0.3, 0.0), 0.3));
}

#[test]
fn a_solid_adds_to_the_body_and_a_hollow_cuts_from_it() {
    let (head, ear) = (ball(Bone::Head, Vec3::ZERO, 0.4), Vec3::X * 0.5);
    let two = [head, ball(Bone::Ear, ear, 0.4).blend(0.1)];
    let (body, middle) = (field(&two), Vec3::X * 0.25);
    assert!(close(body.distance(middle), 0.05 - 0.025));
    assert!(close(body.some(middle, 0.1, |_| true), 0.05 - 0.05));
    assert!(close(
        body.some(middle, 0.0, |own| own.bone == Bone::Ear),
        0.05
    ));
    assert!(close(body.distance(Vec3::X * -0.3), 0.1));
    let cut = field(&[head, ball(Bone::Head, Vec3::X * 0.2, 0.2).hollow()]);
    assert!(close(cut.distance(Vec3::X * 0.2), 0.1));
    assert!(close(cut.distance(Vec3::X * 0.05), -0.05));
    assert!(close(cut.distance(Vec3::X * -0.1), -0.1));
    assert!(close(cut.distance(Vec3::X * 0.6), 0.4));
    let soft = field(&[
        head,
        ball(Bone::Head, Vec3::X * 0.2, 0.2).blend(0.2).hollow(),
    ]);
    assert!(close(soft.distance(Vec3::X * 0.05), -0.0375));
}

#[test]
fn what_is_loose_is_no_part_of_the_body_and_a_hollow_none_of_its_solids() {
    let far = Vec3::X;
    let all = field(&[
        ball(Bone::Head, Vec3::ZERO, 0.4),
        loose(ball(Bone::Head, far, 0.2)),
        ball(Bone::Head, Vec3::NEG_X, 0.2).hollow(),
        ball(Bone::Ear, Vec3::Y, 0.4),
    ]);
    assert!(close(all.distance(far), 0.8));
    assert!(close(all.from(far, |_| true), -0.1));
    assert!(close(all.from(Vec3::NEG_X, |_| true), 0.8));
    assert!(close(all.from(Vec3::Y, |own| own.bone == Bone::Head), 0.8));
    let head = |p| all.part(Bone::Head, p, 9.0);
    assert!(close(head(far), 0.8) && close(head(Vec3::NEG_X), 0.8));
    assert!(close(head(Vec3::Y), 0.8));
    assert!(close(all.part(Bone::Head, far, 0.3), 0.3));
    assert!(close(all.part(Bone::Ear, Vec3::Y, 9.0), -0.2));
    assert!(close(all.part(Bone::Tail, Vec3::Y, 9.0), 9.0));
}

#[test]
fn a_seam_lies_midway_between_a_bone_and_the_rest() {
    let (head, body) = (Vec3::Y, Vec3::ZERO);
    let two = field(&[ball(Bone::Hips, body, 0.4), ball(Bone::Head, head, 0.4)]);
    let seam = |y: f32| two.seam(Vec3::Y * y, |own| own == Bone::Head);
    assert!(close(seam(0.5), 0.0));
    assert!(close(seam(0.7), -0.4));
    assert!(close(seam(0.1), 0.8));
}

#[test]
fn bounds_and_top_hold_all_that_is_whole_and_an_empty_field_has_some() {
    let at = Vec3::new(0.5, 1.0, -0.2);
    let two = field(&[
        ball(Bone::Hips, Vec3::ZERO, 0.4),
        loose(ball(Bone::Head, at, 0.2)),
        ball(Bone::Head, Vec3::Y * 5.0, 1.0).hollow(),
    ]);
    let near = |[low, high]: [Vec3; 2], a: Vec3, b: Vec3| {
        assert!(low.distance(a) < 1e-5, "{low} {a}");
        assert!(high.distance(b) < 1e-5, "{high} {b}");
    };
    let half = Vec3::splat(0.2);
    near(
        two.bounds(),
        Vec3::new(-0.2, -0.2, -0.3),
        Vec3::new(0.6, 1.1, 0.2),
    );
    near(two.bounds_of(|own| own.bone == Bone::Hips), -half, half);
    let least = Vec3::splat(0.1);
    near(two.bounds_of(|_| false), -least, least);
    assert!(close(two.top(), 1.1));
    assert!(close(field(&[]).top(), 0.0));
}

#[test]
fn a_whole_pattern_gives_each_sound_piece_on_its_bone_and_its_own_scale() {
    let broken = ball(Bone::Tail, Vec3::ZERO, f32::NAN);
    let pattern = Build::default().pattern(Fabric::VELVET.dyed([0.5; 3]));
    let pattern = pattern.with([broken]);
    let rest = Frames::rest(&pattern);
    let whole = Field::new(&pattern, &rest);
    assert_eq!(whole.solids.len(), pattern.pieces.len() - 1);
    assert!(Bone::ALL.iter().all(|bone| {
        let own = rest.bone(*bone, true);
        whole.frame(*bone) == own && *bone != Bone::Fore || own != Mat4::IDENTITY
    }));
    assert!(whole.solids.iter().all(|solid| {
        let world = rest.bone(solid.piece.bone, true) * placed(&solid.piece);
        solid.into.abs_diff_eq(world.inverse(), 1e-6)
    }));
    let high = rest.origin(Bone::Head, false).y + 0.37;
    assert!(close(whole.unit, high / 1.45));
    let scaled = |by: f32| {
        let mut own = pattern.clone();
        own.rig.hips = own.rig.hips.map(|x| x * by);
        Field::new(&own, &Frames::rest(&own)).unit
    };
    assert!(close(scaled(-900.0), 0.05) && close(scaled(900.0), 20.0));
}

#[test]
fn a_stout_field_grows_what_is_thin_and_fills_its_hollows() {
    let thin = ball(Bone::Ear, Vec3::Y, 0.02);
    let hollow = |bone, at| ball(bone, at, 0.1).hollow();
    let own = field(&[
        ball(Bone::Head, Vec3::ZERO, 0.4),
        hollow(Bone::Head, Vec3::X * 0.2),
        thin,
        hollow(Bone::Ear, Vec3::Y),
    ]);
    let stout = own.stout(0.05);
    let bones: Vec<(Bone, bool)> = stout
        .solids
        .iter()
        .map(|solid| (solid.piece.bone, solid.hollow()))
        .collect();
    let wanted = [(Bone::Head, false), (Bone::Head, true), (Bone::Ear, false)];
    assert_eq!(bones, wanted);
    assert!(close(stout.part(Bone::Ear, Vec3::Y, 9.0), -0.05));
    assert!(stout.frames == own.frames && close(stout.unit, own.unit));
}

#[test]
fn a_slope_points_away_from_a_solid_and_up_where_there_is_none() {
    let off = |p: Vec3| p.length() - 0.3;
    let dir = Vec3::new(1.0, -2.0, 2.0) / 3.0;
    assert!(slope(dir, 1e-2, off).distance(dir) < 1e-3);
    assert_eq!(slope(Vec3::ZERO, 1e-2, |_| 0.0), Vec3::Y);
}

#[test]
fn a_ray_is_stopped_at_the_first_skin_it_meets() {
    let skin = |p: Vec3| (p.length() - 0.3).min((p - Vec3::Z * 2.0).length() - 0.3);
    let from = Vec3::new(0.0, 0.0, -1.0);
    let met = hit(from, Vec3::Z, 4.0, skin);
    assert!(met.is_some_and(|p| p.distance(Vec3::Z * -0.3) < 1e-5 && skin(p) < 0.0));
    assert_eq!(hit(from, Vec3::Z, 0.6, skin), None);
    assert_eq!(hit(from, Vec3::Y, 4.0, skin), None);
    assert!(hit(from, Vec3::Z, 0.705, skin).is_some());
    for skin in [10.0, 10.5] {
        let deep = |p: Vec3| skin - p.z;
        let met = hit(Vec3::ZERO, Vec3::Z, 96.0, deep);
        assert!(met.is_some_and(|p| deep(p) < 0.0 && deep(p) > -1e-3));
    }
    let inside = hit(Vec3::ZERO, Vec3::Z, 4.0, skin);
    assert_eq!(inside, Some(Vec3::ZERO));
}
