use loom_render::Vec3;
use plush_loom::{
    Activity, BodyShape, Expression, Idle, Look, PartSlot, Quadruped, Species, activity_pose,
    articulate, standard_rig,
};

use crate::articulation::{ACTIVITIES, EXPRESSIONS, still};
use crate::reaction::lowest;

#[test]
fn the_standard_shape_draws_exactly_the_standard_figure() {
    let shape = BodyShape::standard();
    for activity in ACTIVITIES {
        for expression in EXPRESSIONS {
            let pose = activity_pose(activity, expression, 2.1);
            let idle = Idle::sample(1.3, 0.4);
            let look = Look {
                face: expression.face(),
                idle,
                ear_bounce: 0.03,
                wing_spread: 1.0,
            };
            let was = articulate(&standard_rig(), &pose, expression, idle, 0.03);
            assert_eq!(shape.articulate(&pose, &look), was);
        }
    }
}

#[test]
fn every_species_stands_on_the_ground_with_its_own_silhouette() {
    let pose = activity_pose(Activity::Idle, Expression::Neutral, 0.0);
    let frames = Species::ALL.map(|s| s.shape().articulate(&pose, &Look::default()));
    for (i, (frame, species)) in frames.iter().zip(Species::ALL).enumerate() {
        let low = lowest(frame, |_| true);
        assert!((0.0..0.03).contains(&low), "{species:?} stands at {low}");
        assert!(frame.parts.iter().all(|part| part.size.min_element() > 0.0));
        let paired = |slot| frame.parts.iter().filter(|part| part.slot == slot).count();
        assert_eq!((paired(PartSlot::Eye), paired(PartSlot::Foot)), (2, 2));
        let wings = if species == Species::Bird { 4 } else { 0 };
        assert_eq!(paired(PartSlot::Wing), wings);
        for other in frames.iter().skip(i + 1) {
            assert_ne!(frame.parts, other.parts);
        }
    }
}

#[test]
fn wings_open_from_the_back_to_the_sides() {
    let pose = activity_pose(Activity::Idle, Expression::Neutral, 0.0);
    let shape = Species::Bear.shape().winged(Vec3::new(0.4, 0.8, 0.1));
    let span = |wing_spread| {
        let look = Look {
            wing_spread,
            ..Look::default()
        };
        let frame = shape.articulate(&pose, &look);
        let wings = frame
            .parts
            .iter()
            .filter(|part| part.slot == PartSlot::Wing);
        wings.map(|part| part.local.w_axis.x).fold(0.0, f32::max)
    };
    assert!(span(1.0) > span(0.5) && span(0.5) > span(0.0) + 0.1);
    assert_eq!(span(f32::NAN).to_bits(), span(0.0).to_bits());
}

#[test]
fn a_quadruped_keeps_planted_paws_still_and_stands_without_moving_them() {
    let rig = Quadruped::default();
    let step = rig.cycle / 200.0;
    let rest = rig.standing(Idle::sample(0.0, 0.0)).feet;
    let mut prior = rig.walking(0.0, 1.0, still(0.0));
    let mut reached = rig.articulate(&prior, &Look::default());
    for i in 1..=400_u16 {
        let gone = f32::from(i) * step;
        assert_eq!(rig.standing(Idle::sample(gone, 0.0)).feet, rest);
        let pose = rig.walking(gone, 1.0, still(0.0));
        let planted = pose.feet.iter().zip(prior.feet).filter(|(now, was)| {
            assert!(now.distance(*was) < 0.03);
            now.y <= 0.0 && was.y <= 0.0
        });
        let planted: Vec<_> = planted.collect();
        assert!(planted.len() >= 2, "only {} paws down", planted.len());
        for (now, was) in planted {
            assert!((was.z - now.z - step).abs() < 1e-4, "a planted paw slid");
        }
        let frame = rig.articulate(&pose, &Look::default());
        assert!(lowest(&frame, |_| true) > -1e-4);
        for (now, was) in frame.parts.iter().zip(&reached.parts) {
            assert!(now.local.is_finite());
            assert!(
                now.local.w_axis.distance(was.local.w_axis) < 0.05,
                "{:?}",
                now.slot
            );
        }
        (prior, reached) = (pose, frame);
    }
    let bad = rig.walking(f32::NAN, f32::NAN, still(0.0));
    assert_eq!(bad.feet, rest);
}
