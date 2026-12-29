use super::*;
use crate::count::tests::any::{config, vec3, way};
use proptest::prelude::*;

type Ways = Vec<([Vec3; 2], f64)>;

fn ways() -> impl Strategy<Value = Ways> {
    let wild = prop::num::f32::NORMAL | prop::num::f32::ZERO;
    let any = prop::array::uniform3(wild).prop_map(Vec3::from);
    let own = prop_oneof![vec3(1.0), any];
    let two = prop::array::uniform2(own);
    prop::collection::vec((two, 0.0_f64..2.0), 0..8)
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn whatever_the_ways_a_turn_only_turns(ways in ways()) {
        let own = turn(ways.into_iter());
        prop_assert!(own.is_finite());
        let [x, y, z] = [Vec3::X, Vec3::Y, Vec3::Z].map(|way| own.transform_vector3(way));
        prop_assert!(x.cross(y).distance(z) < 1e-5, "{own}");
        for (way, other) in [(x, y), (y, z), (z, x)] {
            prop_assert!((way.length() - 1.0).abs() < 1e-5 && way.dot(other).abs() < 1e-5);
        }
        prop_assert_eq!(own.w_axis, Vec3::ZERO.extend(1.0));
    }

    #[test]
    fn a_turn_is_found_from_any_seat_that_tells_of_one(
        axis in way(),
        angle in -3.1_f32..3.1,
        seat in prop::collection::vec(vec3(1.0), 2..8),
    ) {
        let wide = |a: &Vec3| seat.iter().map(|b| a.cross(*b).length()).fold(0.0, f32::max);
        prop_assume!(seat.iter().map(wide).fold(0.0, f32::max) > 0.1);
        let own = Mat4::from_axis_angle(axis, angle);
        let miss = off(fitted(own, &seat), own);
        prop_assert!(miss < 1e-4, "{miss}");
    }
}
