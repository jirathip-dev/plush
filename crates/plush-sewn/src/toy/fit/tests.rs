use std::f32::consts::PI;

use super::*;

#[cfg(not(target_family = "wasm"))]
mod property_fit;

const ANGLES: [f32; 11] = [
    0.0,
    1e-6,
    1e-3,
    0.1,
    1.0,
    2.5,
    PI - 1e-3,
    PI - 1e-5,
    PI,
    -0.1,
    -3.0,
];
const AXES: [Vec3; 6] = [
    Vec3::X,
    Vec3::Y,
    Vec3::Z,
    Vec3::new(1.0, 1.0, 0.0),
    Vec3::new(-1.0, 2.0, 3.0),
    Vec3::new(0.2, -3.0, 0.1),
];

fn all() -> impl Iterator<Item = Mat4> {
    let angles = ANGLES.into_iter();
    angles.flat_map(|angle| AXES.map(|axis| Mat4::from_axis_angle(axis.normalize(), angle)))
}

fn fitted(turned: Mat4, ways: &[Vec3]) -> Mat4 {
    let to = |way: &Vec3| ([*way, turned.transform_vector3(*way)], 0.7);
    turn(ways.iter().map(to))
}

fn off(one: Mat4, other: Mat4) -> f32 {
    let ways = [Vec3::X, Vec3::Y, Vec3::Z];
    let off = ways.map(|way| (one.transform_vector3(way)).distance(other.transform_vector3(way)));
    off.into_iter().fold(0.0, f32::max)
}

#[test]
fn a_turn_is_found_from_a_thin_flat_wide_or_deep_seat_of_any_size() {
    let seats: [&[Vec3]; 4] = [
        &[Vec3::X, Vec3::Z],
        &[Vec3::X, Vec3::NEG_X, Vec3::Z * 0.01, Vec3::NEG_Z * 0.01],
        &[Vec3::X, Vec3::Y * 0.3, Vec3::ONE],
        &[Vec3::new(1.0, 2.0, 0.0), Vec3::new(1.0, 1.0, 0.1)],
    ];
    for own in all() {
        for seat in seats {
            for size in [1e-4, 0.03, 1.0, 1e5] {
                let seat: Vec<_> = seat.iter().map(|way| *way * size).collect();
                let got = fitted(own, &seat);
                assert!(off(got, own) < 2e-5, "{own} by {size}: {got}");
                assert!((got.determinant() - 1.0).abs() < 1e-5, "{got}");
            }
        }
    }
}

#[test]
fn a_single_way_turns_by_the_least_that_brings_it_there() {
    for own in all() {
        for way in AXES {
            let got = fitted(own, &[way]);
            let there = own.transform_vector3(way);
            let miss = got.transform_vector3(way).distance(there);
            assert!(miss < 1e-5 * way.length(), "{own} on {way}: {miss}");
            let axis = way.cross(there);
            let still = got.transform_vector3(axis).distance(axis);
            assert!(still < 1e-4 * way.length_squared(), "{own}: {still}");
        }
    }
}

#[test]
fn ways_that_tell_of_no_turn_make_none() {
    assert_eq!(turn(std::iter::empty()), Mat4::IDENTITY);
    let gone = [Vec3::X, Vec3::Y].map(|way| ([way, Vec3::ZERO], 1.0));
    assert_eq!(turn(gone.into_iter()), Mat4::IDENTITY);
    let still = [Vec3::X, Vec3::Y].map(|way| ([way, way * 3.0], 1.0));
    assert!(off(turn(still.into_iter()), Mat4::IDENTITY) < 1e-7);
}

#[test]
fn a_mirrored_seat_is_turned_over_and_never_mirrored() {
    let flat = [[Vec3::X, Vec3::NEG_X], [Vec3::Y, Vec3::Y]].map(|own| (own, 1.0));
    let over = Mat4::from_rotation_y(PI);
    assert!(off(turn(flat.into_iter()), over) < 1e-6);
    let all = [Vec3::X, Vec3::Y, Vec3::Z * 0.5].map(|way| ([way, -way], 1.0));
    let got = turn(all.into_iter());
    assert!((got.determinant() - 1.0).abs() < 1e-6, "{got}");
}

#[test]
fn the_heavier_way_counts_for_more() {
    let to = |angle: f32| Mat4::from_rotation_z(angle).transform_vector3(Vec3::X);
    let got = |heavy: f64| {
        let ways = [([Vec3::X, to(1.0)], heavy), ([Vec3::X, Vec3::X], 1.0)];
        let own = turn(ways.into_iter()).transform_vector3(Vec3::X);
        own.y.atan2(own.x)
    };
    assert!((got(1.0) - 0.5).abs() < 1e-6);
    assert!((got(1e4) - 1.0).abs() < 1e-3 && got(1e-4) < 1e-3);
}
