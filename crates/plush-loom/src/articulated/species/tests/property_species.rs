use loom_render::Vec3;
use proptest::prelude::*;

use crate::PartSlot::{Arm, EarOuter, Eye, Foot, Head, Leg, Paw, Torso, Wing};
use crate::gesture::tests::any::{config, expression, lowest, pose, species};
use crate::{Activity, Expression, Look, Species, activity_pose};

proptest! {
    #![proptest_config(config())]

    #[test]
    fn every_species_stands_on_the_ground_with_its_own_silhouette(
        [own, other] in prop::array::uniform2(species()),
        pose in pose(),
        expression in expression(),
    ) {
        let look = Look { face: expression.face(), ..Look::default() };
        let [one, two] = [own, other].map(|own| own.shape().articulate(&pose, &look).parts);
        prop_assert_eq!(one == two, own == other);
        prop_assert!(one.iter().all(|part| part.size.min_element() > 0.0 && part.local.is_finite()));
        let count = |slot| one.iter().filter(|part| part.slot == slot).count();
        let wings = if own == Species::Bird { 4 } else { 0 };
        prop_assert_eq!([Eye, Foot, Wing].map(count), [2, 2, wings]);
        let stand = activity_pose(Activity::Idle, expression, 0.0);
        let stood = own.shape().articulate(&stand, &look);
        let low = lowest(&stood, |_| true);
        prop_assert!((0.0..0.03).contains(&low), "{own:?} stands at {low}");
        let across = |slot| {
            let own = stood.parts.iter().filter(|part| part.slot == slot);
            own.map(|part| part.local.w_axis.x.signum()).collect::<Vec<_>>()
        };
        prop_assert!([EarOuter, Eye, Arm, Paw, Leg, Foot].map(across).iter().all(|own| *own == [-1.0, 1.0]));
        prop_assert_eq!([Head, Torso].map(across).map(|own| own.len()), [1, 1]);
        prop_assert!(stood.head_top.y > stood.hat_socket.w_axis.y && stood.hat_socket.w_axis.y > 1.0);
    }

    #[test]
    fn wings_open_from_the_back_to_the_sides(
        own in species(),
        less in 0.0_f32..0.5,
        more in 0.05_f32..0.3,
    ) {
        let shape = own.shape().winged(Vec3::new(0.4, 0.8, 0.1));
        let pose = activity_pose(Activity::Idle, Expression::Neutral, 0.0);
        let span = |wing_spread| {
            let parts = shape.articulate(&pose, &Look { wing_spread, ..Look::default() }).parts;
            let wings = parts.iter().filter(|part| part.slot == Wing);
            wings.map(|part| part.local.w_axis.x).fold(0.0, f32::max)
        };
        prop_assert!(span(1.0) > span(0.5));
        prop_assert!(span(less + more) > span(less) + 0.1 * more);
        prop_assert_eq!(span(f32::NAN).to_bits(), span(0.0).to_bits());
    }
}
