use proptest::prelude::*;

use crate::Arms;
use crate::gesture::tests::any::{config, finite};

const SLACK: f32 = 1e-3;

fn numbers(arms: &Arms) -> Vec<f32> {
    let body = [arms.lean, arms.nod, arms.low, arms.tip];
    [arms.right.as_slice(), &arms.left, &arms.bend, &body].concat()
}

prop_compose! {
    fn arms()(
        at in 0.0_f32..1.0,
        pairs in prop::array::uniform3(prop::array::uniform2(-180.0_f32..180.0)),
        body in prop::array::uniform3(-40.0_f32..40.0),
        tip in -180.0_f32..180.0,
    ) -> Arms {
        let [right, left, bend] = pairs;
        Arms::new(at, right, left, bend).body(body, tip)
    }
}

prop_compose! {
    fn work()(mut moments in prop::collection::vec(arms(), 0..6)) -> Vec<Arms> {
        moments.sort_by(|a, b| a.at.total_cmp(&b.at));
        moments
    }
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn work_never_reaches_past_its_moments_and_is_at_rest_before_and_after(
        moments in work(),
        rest in arms(),
        progress in prop_oneof![0.0_f32..1.0, finite()],
    ) {
        let now = numbers(&Arms::sample(&moments, rest, progress));
        let within = (0.0..1.0).contains(&progress);
        let moments = moments.iter().filter(|_| within);
        let all: Vec<_> = moments.chain([&rest]).map(numbers).collect();
        for (n, one) in now.iter().enumerate() {
            let own = || all.iter().filter_map(|arms| arms.get(n)).copied();
            let (low, high) = (own().fold(f32::MAX, f32::min), own().fold(f32::MIN, f32::max));
            prop_assert!((low - SLACK..=high + SLACK).contains(one), "{one} of {low} to {high}");
        }
    }
}
