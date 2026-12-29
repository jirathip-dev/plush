use super::*;
use crate::count::tests::any::{config, way};
use crate::form::solid::tests::any::{inside, piece};
use proptest::prelude::*;

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_hollow_that_shares_a_place_with_a_solid_meets_it(
        own in piece(),
        other in piece(),
        spots in prop::array::uniform2((way(), 0.0_f32..1.0)),
    ) {
        let (own, to) = (sewn(own), sewn(other));
        let [on, under] = [inside(&own, spots[0]), inside(&to, spots[1])];
        let moved = Piece { at: other.at + on - under, ..other };
        prop_assert!(own.meets(&sewn(moved.hollow())));
        prop_assert!(sewn(moved).meets(&own));
    }

    #[test]
    fn a_hollow_further_off_than_its_blend_meets_nothing(
        own in piece(),
        other in piece(),
        dir in way(),
        gap in 0.01_f32..1.0,
    ) {
        let (own, to) = (sewn(own), sewn(other));
        let apart = own.along(dir) + to.along(-dir) + other.blend + gap;
        let moved = Piece { at: other.at + dir * apart, ..other };
        prop_assert!(!own.meets(&sewn(moved.hollow())));
    }
}
