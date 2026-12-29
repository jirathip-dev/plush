use super::*;
use crate::count::{float, noise};
use crate::pattern::Bone;

#[cfg(not(target_family = "wasm"))]
pub(crate) mod any;
#[cfg(not(target_family = "wasm"))]
mod property_solid;

const BAR: Form = Form::Bar {
    to: Vec3::new(0.3, -0.4, 0.1),
    from: 0.12,
    end: 0.05,
};
const PIN: Form = Form::Pin {
    to: Vec3::new(0.0, 0.5, 0.0),
    from: 0.04,
    end: 0.1,
};
const BLOCK: Form = Form::Block {
    size: Vec3::new(0.4, 0.6, 0.8),
    round: 0.05,
};
const BALL: Form = Form::Ball(Vec3::new(0.4, 0.6, 0.8));

fn close(a: f32, b: f32, off: f32) -> bool {
    (a - b).abs() <= off
}

fn same(a: Vec3, b: Vec3) -> bool {
    a.distance(b) < 1e-5
}

pub(super) fn some(i: usize, wide: f32) -> Vec3 {
    let part = |salt: f32| noise(Vec3::new(float(i), salt, float(i) * 0.37) * 5.3) - 0.5;
    Vec3::new(part(0.2), part(7.1), part(13.4)) * wide
}

pub(super) fn lone(at: Vec3, form: Form) -> Piece {
    Piece {
        pair: false,
        ..Piece::new(Bone::Head, at, form)
    }
}

pub(super) fn sewn(piece: Piece) -> Solid {
    Solid::new(piece, placed(&piece))
}

fn nearest_ball(p: Vec3, to: Vec3, from: f32, end: f32) -> f32 {
    let off = |t: f32| (p - to * t).length() - (from + (end - from) * t);
    let (mut low, mut high) = (0.0_f32, 1.0_f32);
    for _ in 0..60 {
        let third = (high - low) / 3.0;
        if off(low + third) < off(high - third) {
            high -= third;
        } else {
            low += third;
        }
    }
    off(low).min(off(0.0)).min(off(1.0))
}

#[test]
fn a_bar_is_as_far_off_as_the_nearest_ball_along_it() {
    let bars = [
        (Vec3::new(0.3, -0.4, 0.1), 0.12, 0.05),
        (Vec3::new(0.0, 0.7, 0.2), 0.05, 0.30),
        (Vec3::new(1.3, 0.2, 0.0), 0.1, 0.1),
        (Vec3::new(0.05, 0.0, 0.0), 0.30, 0.05),
        (Vec3::new(0.05, 0.0, 0.0), 0.05, 0.30),
    ];
    for (to, from, end) in bars {
        for i in 0..400 {
            let p = to * 0.5 + some(i, 3.0);
            let (own, far) = (cone(p, to, from, end), nearest_ball(p, to, from, end));
            assert!(close(own, far, 1e-4), "{to} {from} {end} {p}: {own} {far}");
        }
    }
}

#[test]
fn a_ball_is_exact_and_an_egg_is_true_on_its_skin() {
    let round = |p: Vec3| ellipsoid(p, Vec3::splat(0.3));
    for i in 0..50 {
        let p = some(i, 1.4);
        assert!(close(round(p), p.length() - 0.3, 1e-5), "{p}");
    }
    let half = Vec3::new(0.2, 0.3, 0.4);
    assert!(close(ellipsoid(Vec3::ZERO, half), -0.2, 1e-6));
    for i in 0..50 {
        let on = half * some(i, 1.0).normalize();
        let out = (on / (half * half)).normalize();
        assert!(close(ellipsoid(on, half), 0.0, 1e-6), "{on}");
        assert!(close(ellipsoid(on + out * 1e-2, half), 1e-2, 5e-4), "{on}");
    }
}

#[test]
fn a_block_and_a_pin_are_as_far_off_as_their_faces_edges_and_knob() {
    let half = Vec3::new(0.2, 0.3, 0.4);
    let block = |x, y, z| BLOCK.distance(Vec3::new(x, y, z));
    assert!(close(block(0.0, 0.0, 0.0), -0.2, 1e-6));
    assert!(close(block(0.5, 0.0, 0.0), 0.3, 1e-6));
    assert!(close(block(0.0, -0.4, 0.1), 0.1, 1e-6));
    assert!(close(block(0.0, 0.25, 0.0), -0.05, 1e-6));
    let core = half - 0.05;
    let out = Vec3::new(1.0, 2.0, 2.0) / 3.0;
    assert!(close(BLOCK.distance(core + out * 0.25), 0.2, 1e-5));
    assert!(close(BLOCK.distance(-(core + out * 0.25)), 0.2, 1e-5));
    let pin = |x, y| PIN.distance(Vec3::new(x, y, 0.0));
    assert!(close(pin(0.3, 0.2), 0.26, 1e-5));
    assert!(close(pin(0.3, 0.5), 0.2, 1e-5));
    assert!(close(pin(0.0, -0.3), 0.26, 1e-5));
    assert!(close(pin(0.0, 0.8), 0.2, 1e-5));
}

#[test]
fn no_point_of_a_solid_lies_beyond_its_reach_its_box_or_its_plane() {
    for form in [BALL, BAR, PIN, BLOCK] {
        for (flat, pair) in [(1.0, false), (0.4, true), (1.7, false)] {
            let at = Vec3::new(3.0, 0.2, -0.3);
            let turned = lone(at, form).turned(Vec3::new(20.0, -50.0, 70.0));
            let own = sewn(Piece { pair, ..turned }.flat(flat));
            let [low, high] = own.around();
            let dir = some(3, 1.0).normalize();
            let mut furthest = f32::MIN;
            for i in 0..3000 {
                let p = own.middle + some(i, 2.4);
                if own.distance(p) > 0.0 {
                    continue;
                }
                assert!(own.least(p) <= 1e-5, "{form:?} {p}");
                furthest = furthest.max(p.dot(dir));
                assert!(p.cmpge(low).all() && p.cmple(high).all(), "{form:?} {p}");
                let twin = p.with_x(-p.x);
                let boxed = twin.cmpge(low).all() && twin.cmple(high).all();
                assert_eq!(boxed, pair, "{form:?} {twin}");
            }
            let plane = own.along(dir);
            assert!(furthest <= plane + 1e-5, "{form:?} {furthest} {plane}");
            assert!(furthest > plane - 0.12, "{form:?} {furthest} {plane}");
        }
    }
}

#[test]
fn a_form_reaches_and_stands_as_far_as_its_own_sizes_say() {
    let at = |form: Form| form.reach();
    assert_eq!(at(BALL), (Vec3::ZERO, 0.4));
    let (middle, far) = at(BLOCK);
    assert!(middle == Vec3::ZERO && close(far, 1.16_f32.sqrt() * 0.5, 1e-6));
    let (middle, far) = at(PIN);
    assert!(same(middle, Vec3::Y * 0.25) && close(far, 0.35, 1e-6));
    let (middle, far) = at(BAR);
    let long = 0.26_f32.sqrt() * 0.5;
    assert!(same(middle, Vec3::new(0.15, -0.2, 0.05)) && close(far, long + 0.12, 1e-6));
    let up = Vec3::Y * 2.0;
    for (form, tall) in [(BALL, 0.6), (BLOCK, 0.6), (PIN, 1.2), (BAR, 0.24)] {
        assert!(close(form.along(up), tall, 1e-6), "{form:?}");
    }
    assert!(close(BAR.along(-up), 0.9, 1e-6));
    let out = Vec3::new(1.0, 2.0, 2.0) / 3.0;
    let corner = (0.15 + 0.5 + 0.7) / 3.0 + 0.05;
    assert!(close(BLOCK.along(out), corner, 1e-6));
    assert!(close(BLOCK.along(-out), corner, 1e-6));
}

#[test]
fn a_flat_piece_measures_in_the_world_and_not_in_its_own_squeezed_space() {
    let ball = Form::Ball(Vec3::splat(0.4));
    let thin = sewn(lone(Vec3::ZERO, ball).flat(0.5));
    for (p, far) in [(Vec3::Z * 0.3, 0.2), (Vec3::X * 0.5, 0.3)] {
        assert!(close(thin.distance(p), far, 2e-3), "{p}");
        assert!(close(thin.distance(-p), far, 2e-3), "{p}");
    }
    let half = Vec3::new(0.2, 0.2, 0.1);
    for i in 0..60 {
        let on = half * some(i, 1.0).normalize();
        let p = on + (on / (half * half)).normalize() * 5e-3;
        let own = thin.distance(p);
        assert!(close(own, 5e-3, 3e-4), "{p}: {own}");
    }
    let thick = sewn(lone(Vec3::ZERO, ball).flat(10.0));
    assert!(close(thick.distance(Vec3::Z * 2.1), 0.05, 1e-3));
}

#[test]
fn a_piece_as_thick_as_it_is_drawn_is_as_far_off_as_its_form() {
    for flat in [1.0, 1.0005, 0.9995] {
        let own = sewn(lone(Vec3::ZERO, BALL).flat(flat));
        for p in (0..50).map(|i| some(i, 2.0)) {
            assert_eq!(own.distance(p), BALL.distance(p));
        }
    }
}

#[test]
fn a_thin_edge_keeps_the_distance_the_toys_are_baked_with() {
    let ball = Form::Ball(Vec3::splat(0.1));
    let thin = sewn(lone(Vec3::ZERO, ball).flat(0.1));
    let p = Vec3::new(0.045, 0.0, 0.004);
    assert!(
        close(thin.distance(p), 0.001_438_6, 1e-6),
        "{}",
        thin.distance(p)
    );
}

#[test]
fn a_pair_is_the_same_on_both_sides_and_a_lone_piece_is_not() {
    let form = Form::Ball(Vec3::splat(0.2));
    let at = Vec3::new(0.4, 0.1, 0.0);
    let (pair, lone) = (sewn(Piece::new(Bone::Arm, at, form)), sewn(lone(at, form)));
    let twin = at.with_x(-0.4);
    assert!(same(pair.fold(twin), at) && same(pair.fold(at), at));
    assert!(same(lone.fold(twin), twin));
    assert!(close(pair.least(twin), -0.1, 1e-6) && close(lone.least(twin), 0.7, 1e-6));
    let edge = Vec3::splat(0.1);
    let [low, high] = lone.around();
    assert!(same(low, at - edge) && same(high, at + edge));
    let [low, high] = pair.around();
    assert!(same(low, twin - edge) && same(high, at + edge));
    assert!(same(pair.middle(), at));
    assert!(!pair.hollow() && sewn(pair.piece.hollow()).hollow());
}

#[test]
fn what_is_met_joins_softly_and_what_is_out_of_reach_changes_nothing() {
    let own = sewn(lone(Vec3::ZERO, Form::Ball(Vec3::splat(0.2))));
    let p = Vec3::X * 0.3;
    assert!(close(own.met(1.0, p, 0.0), 0.2, 1e-6));
    assert!(close(own.met(0.1, p, 0.0), 0.1, 0.0));
    assert!(close(own.met(0.2, p, 0.1), 0.175, 1e-6));
    assert!(close(own.met(0.15, p, 0.1), 0.14375, 1e-6));
    assert!(close(own.met(0.05, p, 0.1), 0.05, 0.0));
}

#[test]
fn a_piece_turns_about_z_then_y_then_x_and_is_then_moved() {
    let at = Vec3::new(1.0, 2.0, 3.0);
    let moved = |x, y, z, p: Vec3| {
        let piece = lone(at, BALL).turned(Vec3::new(x, y, z));
        placed(&piece).transform_point3(p) - at
    };
    assert!(same(moved(0.0, 0.0, 90.0, Vec3::X), Vec3::Y));
    assert!(same(moved(90.0, 0.0, 90.0, Vec3::X), Vec3::Z));
    assert!(same(moved(90.0, 90.0, 0.0, Vec3::Z), Vec3::X));
    assert!(same(moved(0.0, 90.0, 90.0, Vec3::Y), Vec3::Z));
}

#[test]
fn a_piece_with_any_number_that_is_not_finite_is_not_sound() {
    let good = lone(Vec3::ZERO, BALL);
    assert!(good.sound());
    let bad = Vec3::new(0.0, f32::NAN, 0.0);
    let broken = [
        Piece { at: bad, ..good },
        good.turned(bad),
        good.blend(f32::NAN),
        good.flat(f32::NAN),
        good.flat(f32::INFINITY),
        good.flat(0.0),
        good.flat(-1.0),
        lone(Vec3::ZERO, Form::Ball(Vec3::ZERO)),
    ];
    for piece in broken {
        assert!(!piece.sound(), "{piece:?}");
    }
}

#[test]
fn a_form_is_sound_with_finite_sizes_and_some_reach() {
    let (to, down) = (Vec3::Y, f32::NEG_INFINITY);
    let bar = |to, from, end| Form::Bar { to, from, end };
    let block = |size, round| Form::Block { size, round };
    for form in [BALL, BAR, PIN, BLOCK, bar(to, 0.0, 0.1), bar(to, 0.1, 0.0)] {
        assert!(form.sound(), "{form:?}");
    }
    let bad = [
        Form::Ball(Vec3::new(down, 1.0, 1.0)),
        Form::Ball(Vec3::splat(-1.0)),
        bar(to * f32::INFINITY, 0.1, 0.1),
        bar(to, down, 0.1),
        bar(to, 0.1, down),
        bar(Vec3::ZERO, 0.0, 0.0),
        block(Vec3::ONE, f32::NAN),
        block(Vec3::new(down, 1.0, 1.0), 0.1),
        block(Vec3::splat(1e30), 0.1),
    ];
    for form in bad {
        assert!(!form.sound(), "{form:?}");
    }
}
