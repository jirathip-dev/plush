use super::*;
use crate::tests::cycles::{config, finite};
use crate::walk::tests::slope;
use proptest::prelude::*;

fn spot() -> impl Strategy<Value = [f32; 2]> {
    prop::array::uniform2(-5.0_f32..5.0)
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn the_plane_of_any_point_of_a_slope_is_the_slope(
        ground in slope(),
        here in spot(),
        there in spot(),
    ) {
        let told = ground.at(here[0], here[1]).plane(here, there);
        let floor = ground.at(there[0], there[1]).height;
        prop_assert!((told - floor).abs() < 1e-5, "{told} not {floor}");
    }

    #[test]
    fn a_level_floor_is_as_high_everywhere(height in finite(), x in finite(), z in finite()) {
        let at = Level(height).at(x, z);
        prop_assert_eq!(at, GroundPoint { height, slope: [0.0; 2] });
        prop_assert_eq!(at.plane([0.0; 2], [1.0, -1.0]).to_bits(), (height + 0.0).to_bits());
    }
}
