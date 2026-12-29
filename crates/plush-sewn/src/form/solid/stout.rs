use super::*;
use crate::pattern::Bone;

fn piece(at: Vec3, form: Form) -> Piece {
    Piece {
        pair: false,
        ..Piece::new(Bone::Foot, at, form)
    }
}

fn stouter(form: Form, flat: f32) -> Piece {
    piece(Vec3::ZERO, form).flat(flat).stouter(0.05)
}

fn same(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn a_ball_and_a_block_grow_to_twice_the_least_on_every_side_of_the_world() {
    let thin = Vec3::new(0.3, 0.02, 0.1);
    let full = Vec3::new(0.3, 0.1, 0.2);
    let grown = stouter(Form::Ball(thin), 0.5);
    assert_eq!((grown.form, grown.flat), (Form::Ball(full), 0.5));
    let round = 0.01;
    let grown = stouter(Form::Block { size: thin, round }, 0.5);
    let wanted = Form::Block { size: full, round };
    assert_eq!((grown.form, grown.flat), (wanted, 0.5));
}

#[test]
fn a_bar_and_a_pin_grow_thick_and_keep_where_they_end() {
    let to = Vec3::new(0.0, 0.4, 0.2);
    let made: [fn(Vec3, f32, f32) -> Form; 2] = [
        |to, from, end| Form::Bar { to, from, end },
        |to, from, end| Form::Pin { to, from, end },
    ];
    for form in made {
        let grown = stouter(form(to, 0.01, 0.03), 0.5);
        let kept = Vec3::new(0.0, 0.4, 0.1);
        assert_eq!((grown.form, grown.flat), (form(kept, 0.05, 0.05), 1.0));
        let grown = stouter(form(to, 0.2, 0.03), 0.5);
        assert_eq!((grown.form, grown.flat), (form(to, 0.2, 0.05), 0.5));
        let grown = stouter(form(to, 0.03, 0.1), 0.1);
        assert_eq!(grown.form, form(kept * Vec3::new(1.0, 1.0, 0.4), 0.05, 0.1));
        assert!(same(grown.flat, 0.5));
    }
}

#[test]
fn what_is_loose_hollow_or_nothing_does_not_grow() {
    let thin = piece(Vec3::ZERO, Form::Ball(Vec3::splat(0.02)));
    let loose = Piece {
        loose: true,
        ..thin
    };
    let nothing = [
        Form::Ball(Vec3::new(0.0, 0.02, 0.02)),
        Form::Block {
            size: Vec3::new(0.02, 0.0, 0.02),
            round: 0.0,
        },
        Form::Bar {
            to: Vec3::Y,
            from: 0.0,
            end: 0.0,
        },
        Form::Pin {
            to: Vec3::Y,
            from: 0.0,
            end: 0.0,
        },
    ];
    let nothing = nothing.map(|form| piece(Vec3::ZERO, form));
    for piece in nothing.into_iter().chain([loose, thin.hollow()]) {
        assert_eq!(piece.stouter(0.05), piece);
    }
    assert_ne!(thin.stouter(0.05), thin);
}

#[test]
fn a_foot_that_grows_stays_as_deep_in_the_floor_as_it_was() {
    let sewn = |high: f32| {
        let piece = piece(Vec3::Y * high, Form::Ball(Vec3::splat(0.04)));
        Solid::new(piece, placed(&piece))
    };
    let low = |solid: Solid| -solid.along(Vec3::NEG_Y);
    for (high, was, now) in [(0.02, 0.0, 0.0), (-0.1, -0.12, -0.12), (0.03, 0.01, 0.0)] {
        assert!(same(low(sewn(high)), was));
        assert!(same(low(sewn(high).stouter(0.05)), now), "{high}");
    }
    let up = sewn(1.0).stouter(0.05);
    assert!(same(up.middle().y, 1.0) && same(low(up), 0.95));
    let whole = sewn(0.02).stouter(0.01);
    assert!(same(whole.middle().y, 0.02) && same(low(whole), 0.0));
}

#[test]
fn only_a_piece_that_was_too_thin_is_grown_and_sewn_down() {
    let own = |wide: f32| {
        let own = piece(Vec3::Y, Form::Ball(Vec3::splat(wide)));
        let own = Piece { loose: true, ..own };
        Solid::new(own, placed(&own))
    };
    assert!(own(0.3).grown(0.05).is_none());
    let grown = own(0.02).grown(0.05);
    let piece = grown.map(|solid| (solid.piece.form, solid.piece.loose, solid.middle()));
    let wanted = (Form::Ball(Vec3::splat(0.1)), false, Vec3::Y);
    assert_eq!(piece, Some(wanted));
}
