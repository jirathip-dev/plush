use super::*;
use crate::pattern::Bone;

#[test]
fn an_egg_is_as_deep_as_its_least_half_only_nearer_its_middle_than_a_millionth() {
    let half = Vec3::new(1.0, 2.0, 1.0);
    let at = |y: f32| ellipsoid(Vec3::Y * y, half);
    assert!((at(4e-6) + 1.999_996).abs() < 1e-6, "{}", at(4e-6));
    assert_eq!(at(3.9e-6), -1.0);
    assert_eq!(at(0.0), -1.0);
}

#[test]
fn a_solid_just_out_of_reach_is_not_measured() {
    let egg = Form::Ball(Vec3::new(1.0, 2.0, 2.0));
    let own = Piece {
        pair: false,
        ..Piece::new(Bone::Head, Vec3::ZERO, egg)
    };
    let own = Solid::new(own, Mat4::IDENTITY);
    let p = Vec3::new(3.0, 4.0, 0.0);
    assert_eq!(own.least(p), 4.0);
    assert_eq!(own.met(4.0, p, 0.0), 4.0);
    assert!((own.met(4.001, p, 0.0) - 3.540_873_3).abs() < 1e-5);
}

#[test]
fn an_even_bar_measures_the_same_beside_its_ends_as_beside_its_middle() {
    for (long, z) in [(5.0, 0.0), (10.0, 0.0), (9.0, 0.1), (6.0, 0.3)] {
        for x in (1..=20_u8).map(f32::from) {
            let at = |y: f32| cone(Vec3::new(x * 0.1, y, z), Vec3::Y * long, 0.25, 0.25);
            let middle = at(long * 0.5);
            assert_eq!([at(0.0), at(long)], [middle; 2], "{long} {x} {z}");
        }
    }
}
