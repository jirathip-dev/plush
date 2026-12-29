use super::*;
use crate::count::tests::any::{config, vec3, way};
use crate::form::solid::tests::any::piece;
use proptest::prelude::*;

fn pieces() -> impl Strategy<Value = Vec<Piece>> {
    let bones = prop::sample::select(Bone::ALL.to_vec());
    let own = (bones, piece()).prop_map(|(bone, own)| Piece { bone, ..own });
    prop::collection::vec(own, 1..6)
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_place_is_in_the_body_exactly_if_it_is_in_a_solid(
        pieces in pieces(),
        p in vec3(1.0),
        order in any::<prop::sample::Index>(),
    ) {
        let own = field(&pieces);
        let least = own.solids.iter().map(|solid| solid.distance(p));
        let least = least.fold(FAR, f32::min);
        prop_assume!(least.abs() > 1e-4);
        prop_assert_eq!(own.from(p, |_| true) < 0.0, least < 0.0);
        prop_assert!(least > 0.0 || own.distance(p) < 0.0);
        let mut turned = pieces.clone();
        turned.rotate_left(order.index(pieces.len()));
        prop_assert_eq!(field(&turned).from(p, |_| true) < 0.0, least < 0.0);
        let [low, high] = own.bounds();
        let near = p.cmpge(low - 1e-4).all() && p.cmple(high + 1e-4).all();
        prop_assert!(least > 0.0 || near, "{p} is not from {low} to {high}");
    }

    #[test]
    fn nothing_is_left_of_the_body_where_the_last_hollow_is(
        pieces in pieces(),
        cut in piece(),
        p in vec3(1.0),
    ) {
        let cut = Piece { at: p + cut.at * 0.2, ..cut }.hollow();
        let deep = Solid::new(cut, placed(&cut)).distance(p);
        let own = field(&[pieces, vec![cut]].concat());
        prop_assert!(deep > -1e-4 || own.distance(p) > 0.0, "{deep} deep");
    }

    #[test]
    fn a_seam_is_as_far_from_either_side(pieces in pieces(), p in vec3(1.0)) {
        let own = field(&pieces);
        for bone in Bone::ALL {
            let [here, there] = [own.seam(p, |own| own == bone), own.seam(p, |own| own != bone)];
            prop_assert!((here + there).abs() <= 0.0, "{here} {there}");
        }
    }

    #[test]
    fn a_ray_ends_on_the_first_skin_it_meets_and_a_slope_is_one_long(
        pieces in pieces(),
        from in vec3(1.0),
        ray in way(),
        long in 0.1_f32..3.0,
    ) {
        let own = field(&pieces);
        let at = |p: Vec3| own.distance(p);
        match hit(from, ray, long, at) {
            Some(end) => {
                prop_assert!(at(end) < 0.0);
                let off = end - from;
                prop_assert!(off.dot(ray) <= long + 1e-4 && off.cross(ray).length() < 1e-4);
                let back = end - ray * (long / 96.0 / 8192.0);
                prop_assert!(at(from) < 0.0 || at(back) > -1e-3, "{} deep", at(back));
            }
            None => prop_assert!(at(from) >= 0.0 && at(from + ray * long) >= 0.0),
        }
        prop_assert!((slope(from, 1e-3, at).length() - 1.0).abs() < 1e-5);
    }
}
