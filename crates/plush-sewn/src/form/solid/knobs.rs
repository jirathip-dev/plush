use super::tests::{lone, sewn, some};
use super::*;
use crate::count::float;

const THIN: Form = Form::Pin {
    to: Vec3::Y,
    from: 0.2,
    end: 0.05,
};

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-5
}

fn pins() -> impl Iterator<Item = (Vec3, f32, f32)> {
    let tos = [
        Vec3::Y,
        Vec3::new(0.3, -0.4, 0.1),
        Vec3::new(0.05, 0.0, 0.0),
        Vec3::ZERO,
    ];
    let rounds = [
        (0.2, 0.05),
        (0.2, 0.0),
        (0.2, 0.199),
        (0.1, 0.1),
        (0.05, 0.2),
        (0.0, 0.2),
    ];
    tos.into_iter()
        .flat_map(move |to| rounds.map(|(from, end)| (to, from, end)))
}

#[test]
fn a_thin_knob_leaves_the_far_end_of_a_pin_as_wide_as_its_stem() {
    let own = sewn(lone(Vec3::ZERO, THIN));
    assert!(close(own.distance(Vec3::Y * 1.15), -0.05));
    assert!(close(own.along(Vec3::Y), 1.2));
    assert!(close(own.along(Vec3::NEG_Y), 0.2));
    assert!(close(own.along(Vec3::X), 0.2));
}

#[test]
fn a_pin_with_a_thin_knob_meets_a_hollow_at_the_end_of_its_stem() {
    let own = sewn(lone(Vec3::ZERO, THIN));
    let hollow = |high: f32| {
        let ball = Form::Ball(Vec3::splat(0.2));
        sewn(lone(Vec3::Y * high, ball).blend(0.0).hollow())
    };
    assert!(own.meets(&hollow(1.2)));
    assert!(own.meets(&hollow(1.299)));
    assert!(!own.meets(&hollow(1.301)));
}

#[test]
fn only_a_knob_thinner_than_its_stem_changes_in_the_hull_of_a_pin() {
    let bar = |to, from, end| Form::Bar { to, from, end };
    for (to, from, end) in pins() {
        let hull = Form::Pin { to, from, end }.hull();
        assert_eq!(hull, bar(to, from, if end < from { from } else { end }));
        assert_eq!(bar(to, from, end).hull(), bar(to, from, end));
    }
    let ball = Form::Ball(Vec3::ONE);
    assert_eq!(ball.hull(), ball);
}

#[test]
fn the_plane_of_a_pin_touches_it_and_cuts_nothing_off_whichever_end_is_wider() {
    for (to, from, end) in pins() {
        for flat in [1.0, 0.4, 1.7] {
            let turned = lone(Vec3::splat(0.3), Form::Pin { to, from, end });
            let own = sewn(turned.turned(Vec3::new(20.0, -50.0, 70.0)).flat(flat));
            let name = format!("{to} {from} {end} {flat}");
            for i in 0..200 {
                let dir = some(i, 1.0).normalize();
                let (plane, tip) = (own.along(dir), own.tip(dir));
                assert!(close(tip.dot(dir), plane), "{name} {dir}");
                assert!(own.distance(tip).abs() < 1e-4, "{name} {dir}");
                let share = float(i % 20) / 19.0;
                let world = own.into.inverse();
                let middle = world.transform_point3(to * share * Vec3::new(1.0, 1.0, flat));
                let p = middle + some(i + 200, 0.8);
                let inside = own.distance(p) <= 0.0;
                assert!(!inside || p.dot(dir) <= plane + 1e-5, "{name} {dir} {p}");
            }
        }
    }
}

#[test]
fn a_pin_that_grows_is_lifted_by_the_wider_of_its_ends() {
    let to = Vec3::NEG_Y * 0.3;
    let pin = |from, end| Form::Pin { to, from, end };
    let low = |solid: Solid| -solid.along(Vec3::NEG_Y);
    let own = sewn(lone(Vec3::Y * 0.32, pin(0.02, 0.01)));
    assert!(close(low(own), 0.0));
    let grown = own.stouter(0.05);
    assert_eq!(grown.piece.form, pin(0.05, 0.05));
    assert!(close(low(grown), 0.0));
}
