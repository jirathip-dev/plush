use super::any::{inside, piece, rounds, within};
use super::*;
use crate::count::tests::any::{config, vec3, way};
use crate::form::field::joined;
use proptest::prelude::*;

proptest! {
    #![proptest_config(config())]

    #[test]
    fn no_place_in_any_solid_is_beyond_its_reach_its_box_or_its_plane(
        piece in piece(),
        pair in any::<bool>(),
        spot in (way(), 0.0_f32..1.1),
        dir in way(),
    ) {
        let own = sewn(Piece { pair, ..piece });
        let p = own.fold(within(&own, spot));
        if own.distance(p) <= 0.0 {
            prop_assert!(own.least(p) <= 1e-4, "{p} by {}", own.least(p));
            prop_assert!(p.dot(dir) <= own.along(dir) + 1e-4);
            let [low, high] = own.around();
            for p in [Some(p), pair.then(|| mirrored(p))].into_iter().flatten() {
                let near = p.cmpge(low - 1e-4).all() && p.cmple(high + 1e-4).all();
                prop_assert!(near, "{p} is not from {low} to {high}");
            }
        }
    }

    #[test]
    fn any_bar_is_as_far_off_as_the_nearest_ball_along_it(
        to in vec3(1.0),
        [from, end] in rounds(),
        p in vec3(2.0),
    ) {
        let (own, far) = (cone(p, to, from, end), nearest_ball(p, to, from, end));
        prop_assert!(close(own, far, 1e-3), "{own} {far}");
    }

    #[test]
    fn a_join_is_even_handed_and_never_deeper_than_a_quarter_of_its_blend(
        a in -10.0_f32..10.0,
        b in -10.0_f32..10.0,
        soft in prop_oneof![Just(0.0_f32), 0.0_f32..5.0],
    ) {
        let own = joined(a, b, soft);
        prop_assert_eq!(own.to_bits(), joined(b, a, soft).to_bits());
        let least = a.min(b);
        prop_assert!(own <= least && own >= least - soft * 0.25 - 1e-5, "{own}");
        prop_assert!((a - b).abs() < soft || own.to_bits() == least.to_bits());
    }

    #[test]
    fn meeting_a_solid_only_ever_adds_to_what_is_there(
        piece in piece(),
        spot in (way(), 0.0_f32..3.0),
        d in -1.0_f32..2.0,
        soft in 0.0_f32..0.3,
    ) {
        let own = sewn(piece);
        let p = within(&own, spot);
        let (met, far) = (own.met(d, p, soft), own.distance(p));
        prop_assert!(met <= d);
        prop_assert!(met >= d.min(far) - soft * 0.25 - 1e-5, "{met} from {d} and {far}");
        prop_assert!(far >= -1e-4 || met < 0.0, "{met} within a solid by {far}");
    }

    #[test]
    fn a_stouter_piece_holds_all_it_held_and_grows_only_once(
        piece in piece(),
        least in 0.005_f32..0.2,
        spot in (way(), 0.0_f32..1.0),
    ) {
        let grown = piece.stouter(least);
        prop_assert_eq!(grown.stouter(least), grown);
        let (was, now) = (sewn(piece), sewn(grown));
        prop_assert!(now.distance(inside(&was, spot)) <= 1e-4, "a place fell out");
    }
}
