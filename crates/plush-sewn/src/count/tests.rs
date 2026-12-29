use super::*;
use crate::pattern::{Build, Pattern};
use crate::stuff::Fabric;

#[cfg(not(target_family = "wasm"))]
pub(crate) mod any;
#[cfg(not(target_family = "wasm"))]
mod property_count;

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-6
}

pub(crate) fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-5
}

pub(crate) fn velvet() -> Pattern {
    Build::default().pattern(Fabric::VELVET.dyed([0.5; 3]))
}

#[test]
fn counts_that_do_not_fit_stop_at_the_most() {
    assert_eq!((slot(7), index(7)), (7, 7));
    assert_eq!(index(usize::MAX), u32::MAX);
    assert!(close(float(300), 300.0) && close(float(70_000), 65_535.0));
}

#[test]
fn a_whole_number_is_the_last_one_not_over_the_value() {
    for (value, most, wanted) in [
        (3.0, 9, 3),
        (3.9, 9, 3),
        (0.5, 9, 0),
        (-2.0, 9, 0),
        (9.0, 9, 9),
        (50.0, 9, 9),
        (1.0, 1, 1),
        (1e9, 100_000, 65_535),
        (f32::NAN, 9, 0),
    ] {
        assert_eq!(whole(value, most), wanted, "{value} {most}");
    }
}

#[test]
fn a_step_rises_smoothly_and_a_mix_runs_straight() {
    for (x, wanted) in [
        (1.0, 0.0),
        (2.0, 0.0),
        (2.5, 0.156_25),
        (3.0, 0.5),
        (4.0, 1.0),
        (9.0, 1.0),
    ] {
        assert!(close(step(2.0, 4.0, x), wanted), "{x}");
        assert!(close(step(4.0, 2.0, x), 1.0 - wanted), "{x}");
    }
    assert!(close(mix(2.0, 6.0, 0.25), 3.0) && close(mix(6.0, 2.0, 0.25), 5.0));
    assert_eq!(
        blend([0.0, 1.0, 2.0], [4.0, 1.0, 0.0], 0.5),
        [2.0, 1.0, 1.0]
    );
}

#[test]
fn a_number_that_is_not_finite_is_replaced() {
    assert!(close(finite(2.0, 5.0), 2.0) && close(finite(f32::NAN, 5.0), 5.0));
    assert_eq!(place(Vec3::ONE), Vec3::ONE);
    assert_eq!(place(Vec3::new(1.0, f32::INFINITY, 1.0)), Vec3::ZERO);
    assert!(close(turned(1.25), 0.25) && close(turned(-0.25), 0.75));
    assert!(close(turned(f32::NAN), 0.0));
    let behind = turned(-1e-9);
    assert!(close(behind, 1.0) && behind < 1.0, "{behind}");
    assert_eq!(
        mirrored(Vec3::new(1.0, 2.0, 3.0)),
        Vec3::new(-1.0, 2.0, 3.0)
    );
}

#[test]
fn a_cell_is_the_floor_up_to_its_most() {
    for (value, wanted) in [
        (0.0, 0),
        (2.0, 2),
        (2.7, 2),
        (-0.3, -1),
        (-2.0, -2),
        (-2.7, -3),
        (1e9, 30_000),
        (-1e9, -30_001),
    ] {
        assert_eq!(cell(value), wanted, "{value}");
    }
}

#[test]
fn chance_gives_the_same_even_numbers_for_ever() {
    let known: [((i32, i32, i32), u16); 5] = [
        ((0, 0, 0), 0),
        ((1, 0, 0), 1077),
        ((0, 1, 0), 49606),
        ((0, 0, 1), 64075),
        ((-3, 7, 41), 40490),
    ];
    for ((x, y, z), wanted) in known {
        assert_eq!(chance(x, y, z), f32::from(wanted) / 65_536.0, "{x} {y} {z}");
    }
    let all = (0..20).flat_map(|x| (0..20).map(move |y| chance(x, y, 5)));
    let mean = all.clone().sum::<f32>() / 400.0;
    assert!((mean - 0.5).abs() < 0.05, "{mean}");
    assert!(all.clone().all(|own| (0.0..1.0).contains(&own)));
    assert!(all.clone().any(|own| own < 0.05) && all.clone().any(|own| own > 0.95));
}

#[test]
fn noise_is_chance_at_each_corner_and_smooth_between() {
    let corner = |x, y, z| chance(x, y, z);
    assert!(close(noise(Vec3::new(3.0, -2.0, 5.0)), corner(3, -2, 5)));
    for (off, axis) in [
        (Vec3::X, corner(4, -2, 5)),
        (Vec3::Y, corner(3, -1, 5)),
        (Vec3::Z, corner(3, -2, 6)),
    ] {
        let at = |t: f32| noise(Vec3::new(3.0, -2.0, 5.0) + off * t);
        let from = corner(3, -2, 5);
        assert!(close(at(0.5), f32::midpoint(from, axis)));
        assert!(close(at(0.25), from + (axis - from) * 0.156_25));
    }
    let eight = [0, 1].map(|x| [0, 1].map(|y| [0, 1].map(|z| corner(3 + x, y - 2, 5 + z))));
    let mean = eight.iter().flatten().flatten().sum::<f32>() / 8.0;
    assert!(close(noise(Vec3::new(3.5, -1.5, 5.5)), mean));
}
