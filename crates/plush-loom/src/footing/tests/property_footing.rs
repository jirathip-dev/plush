use plushspec::walk::{Ground, Stance};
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

const HAIR: f32 = 1e-5;
const TREAD: f32 = 0.3;

fn gaps(rig: &PlushRigSpec, stance: &Stance, ground: &dyn Ground) -> [[f32; 3]; 2] {
    let contact = rig.hip_joint[1] + rig.knee[1] + rig.ankle[1];
    rig.skeleton(&stance.pose, 0.0, 0.0).shoe.map(|shoe| {
        let [x, y, z] = stance.place.world.then(&shoe).origin;
        [-HAIR, 0.0, HAIR].map(|hair| y - ground.at(x, z + hair).height - contact)
    })
}

fn awake() -> impl Strategy<Value = Activity> {
    activity().prop_filter("asleep it lies", |activity| *activity != Activity::Sleep)
}

fn towards() -> impl Strategy<Value = Option<[f32; 2]>> {
    prop::option::weighted(0.7, prop::array::uniform2(-3.0_f32..3.0))
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_foot_stays_planted_and_none_sinks_however_a_toy_goes_over_stairs_and_slopes(
        rise in -0.27_f32..0.27,
        on_stairs in any::<bool>(),
        at in prop::array::uniform2(-0.3_f32..0.3),
        heading in -3.0_f32..3.0,
        stride in 0.08_f32..0.25,
        acts in prop::collection::vec((towards(), awake(), expression(), 1_u8..120), 1..5),
        dt in 0.005_f32..0.04,
    ) {
        let Figure { mut gait, rig } = figure()?;
        gait.stride_length = stride;
        let slope = SurfaceQuery::new(|_, z| (rise * z, [0.0, rise]));
        let step = TREAD * rise.abs();
        let stairs = SurfaceQuery::new(|_, z| (step * (z / TREAD).floor(), [0.0; 2]));
        let ground: &dyn Ground = if on_stairs { &stairs } else { &slope };
        let mut walker = FootedWalker::new(&rig, gait, at, heading);
        for (towards, activity, expression, steps) in acts {
            for _ in 0..steps {
                let stance = walker.step(dt, towards, activity, expression, ground);
                let gaps = gaps(&rig, &stance, ground);
                let stands = |gaps: &[f32; 3]| gaps.iter().any(|gap| gap.abs() < 1e-3);
                let is_out = |gaps: &[f32; 3]| gaps.iter().any(|gap| *gap > -1e-3);
                prop_assert!(gaps.iter().any(stands), "{gaps:?}");
                prop_assert!(gaps.iter().all(is_out), "{gaps:?}");
            }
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
