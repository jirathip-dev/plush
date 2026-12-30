use plushspec::walk::Ground;
use plushspec::{PlushGait, PlushRigSpec};
use proptest::prelude::*;
use serde::Deserialize;

use crate::gesture::tests::any::{activity, config, expression, finite};
use crate::{Activity, Expression, FootedWalker, SurfaceQuery, activity_pose};

#[derive(Deserialize)]
struct Figure {
    gait: PlushGait,
    rig: PlushRigSpec,
}

fn figure() -> Result<Figure, TestCaseError> {
    let text = include_str!("../../../../../spec/fixtures/neutral-figure.json");
    serde_json::from_str(text).map_err(|e| TestCaseError::fail(e.to_string()))
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_foot_stays_planted_on_stairs_and_slopes_and_none_sinks_in_a_slope(
        rise in -0.27_f32..0.27,
        stairs in any::<bool>(),
        mut towards in prop::array::uniform2(-3.0_f32..3.0),
        expression in expression(),
        dt in 0.005_f32..0.04,
    ) {
        let Figure { gait, rig } = figure()?;
        let rise = if stairs { rise.abs() } else { rise };
        if stairs {
            towards = [0.0, 3.0];
        }
        let ground = SurfaceQuery::new(|_, z| if stairs {
            (0.3 * rise * (z / 0.3).floor(), [0.0; 2])
        } else {
            (rise * z, [0.0, rise])
        });
        let contact = rig.hip_joint[1] + rig.knee[1] + rig.ankle[1];
        let heading = towards[0].atan2(towards[1]);
        let mut walker = FootedWalker::new(&rig, gait, [0.0; 2], heading);
        for _ in 0..120 {
            let stance = walker.step(dt, Some(towards), Activity::Walk, expression, &ground);
            let shoes = rig.skeleton(&stance.pose, 0.0, 0.0).shoe;
            let shoes = shoes.map(|shoe| stance.place.world.then(&shoe).origin);
            let edge = |z: f32| stairs && (z / 0.3 - (z / 0.3).round()).abs() < 0.03;
            let on_edge = shoes.iter().any(|[_, _, z]| edge(*z));
            let gaps = shoes.map(|[x, y, z]| y - ground.at(x, z).height - contact);
            prop_assert!(on_edge || gaps.iter().any(|gap| gap.abs() < 1e-3), "{gaps:?}");
            prop_assert!(on_edge || gaps.iter().all(|gap| *gap > -1e-3), "{gaps:?}");
        }
    }

    #[test]
    fn a_broken_height_or_slope_is_none(
        height in finite(),
        slope in prop::array::uniform2(prop_oneof![finite(), Just(f32::NAN), Just(f32::INFINITY)]),
        at in prop::array::uniform2(finite()),
    ) {
        let [x, z] = at;
        let own = SurfaceQuery::new(|_, _| (height, slope)).at(x, z);
        let sound = slope.map(|own| if own.is_finite() { own } else { 0.0 });
        prop_assert_eq!((own.height, own.slope), (height, sound));
        prop_assert!(SurfaceQuery::new(|_, _| (f32::NAN, slope)).at(x, z).height.abs() <= 0.0);
    }
    #[test]
    fn a_walkers_motion_runs_on_with_time_and_holds_on_bad_time(
        activity in activity(),
        ticks in prop::collection::vec(prop_oneof![
            2 => 1.8_f32..3.0,
            1 => prop::sample::select(vec![0.0, -1.0, f32::NAN, f32::INFINITY]),
        ], 1..8),
    ) {
        let ground = SurfaceQuery::new(|_, _| (0.0, [0.0; 2]));
        let Figure { gait, rig } = figure()?;
        let mut walker = FootedWalker::new(&rig, gait, [0.0; 2], 0.0);
        let (mut seconds, mut last) = (0.0, walker.pose().clone());
        for dt in [2.0].into_iter().chain(ticks) {
            walker.step(dt, None, activity, Expression::Neutral, &ground);
            let mut now = walker.pose().clone();
            if dt.is_finite() && dt > 0.0 {
                seconds += dt;
                last = now.clone();
                let mut want = activity_pose(activity, Expression::Neutral, 5.2 * seconds);
                let mut pairs = now.numbers_mut().into_iter().zip(want.numbers_mut());
                prop_assert!(pairs.all(|(now, want)| (*now - *want).abs() < 1e-2), "{last:?}");
            }
            prop_assert_eq!(&now, &last, "after {}", dt);
        }
    }
}
