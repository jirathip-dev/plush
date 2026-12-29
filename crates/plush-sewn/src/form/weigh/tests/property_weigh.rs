use std::sync::LazyLock;

use super::*;
use crate::count::tests::any::{config, vec3};
use crate::form::joints::BODY;
use proptest::prelude::*;

static BODIED: LazyLock<(Pattern, Field)> = LazyLock::new(|| {
    let pattern = body();
    let field = Field::new(&pattern, &Frames::rest(&pattern));
    (pattern, field)
});

fn any_pulls() -> impl Strategy<Value = Vec<Pull>> {
    prop::collection::vec((0..BODY, 0.0_f32..1.0), 1..12)
}

fn whole(skin: Skin) -> Result<(), TestCaseError> {
    let sum: f32 = skin.weights.iter().sum();
    prop_assert!((sum - 1.0).abs() < 1e-5, "{sum}");
    prop_assert!(skin.weights.is_sorted_by(|a, b| a >= b), "{skin:?}");
    let mut joints: Vec<usize> = pulls(skin).into_iter().map(|(joint, _)| joint).collect();
    joints.sort_unstable();
    prop_assert!(joints.iter().all(|joint| *joint < BODY), "{joints:?}");
    prop_assert!(joints.is_sorted_by(|a, b| a < b), "{joints:?}");
    Ok(())
}

fn twin(slot: usize) -> Option<usize> {
    let sides = [false, true].into_iter();
    let mut all = sides.flat_map(|right| {
        let bones = Bone::ALL.map(|bone| (joint(bone, right), joint(bone, !right)));
        let rungs = Link::ALL.into_iter().flat_map(move |link| {
            (1..RUNGS).map(move |rung| (link.rung(right, rung), link.rung(!right, rung)))
        });
        bones.into_iter().chain(rungs)
    });
    all.find(|(own, _)| *own == slot).map(|(_, other)| other)
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn any_pulls_make_a_skin_of_four_joints_that_adds_up_to_one(told in any_pulls()) {
        prop_assume!(told.iter().any(|(_, by)| *by > 1e-3));
        let own = skin(told.clone());
        whole(own)?;
        for (joint, _) in pulls(own) {
            prop_assert!(told.iter().any(|(own, _)| *own == joint));
        }
    }

    #[test]
    fn a_blend_pulls_on_no_joint_that_neither_skin_has(
        a in any_pulls(),
        b in any_pulls(),
        by in 0.0_f32..=1.0,
    ) {
        prop_assume!([&a, &b].iter().all(|own| own.iter().any(|(_, by)| *by > 1e-3)));
        let (a, b) = (skin(a), skin(b));
        let own = blended(a, b, by);
        whole(own)?;
        let known = [pulls(a), pulls(b)].concat();
        for (joint, _) in pulls(own) {
            prop_assert!(known.iter().any(|(own, _)| *own == joint));
        }
        prop_assert!(same(&pulls(blended(a, b, 0.0)), &pulls(a), 1e-6));
    }

    #[test]
    fn every_place_follows_the_body_wholly_and_alike_on_both_sides(
        at in vec3(1.0),
        up in 0.0_f32..1.6,
    ) {
        let (pattern, field) = &*BODIED;
        let own = Weigher::new(field, pattern);
        let p = Vec3::new(at.x.abs().max(1e-4), up, at.z);
        let (right, left) = (own.skin(p), own.skin(p.with_x(-p.x)));
        whole(right)?;
        whole(left)?;
        let sorted = |mut all: Vec<Pull>| {
            all.sort_by_key(|(joint, _)| *joint);
            all
        };
        let turned = pulls(left).into_iter();
        let turned = turned.filter_map(|(joint, by)| Some((twin(joint)?, by)));
        let (right, turned) = (sorted(pulls(right)), sorted(turned.collect()));
        prop_assert!(same(&right, &turned, 1e-5), "{right:?} {turned:?}");
    }
}
