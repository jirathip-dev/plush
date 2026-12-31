use plushspec::PlushRigSpec;
use plushspec::walk::{Ground, Stance};
use proptest::prelude::*;

use crate::gesture::tests::any::{Figure, activity, config, expression, figure, finite};
use crate::{Activity, Expression, FootedWalker, SurfaceQuery, activity_pose, standard_rig};

const HAIR: f32 = 1e-5;
const TREAD: f32 = 0.3;
const LOW: f32 = -0.101;

fn shoes(rig: &PlushRigSpec, stance: &Stance) -> [[f32; 3]; 2] {
    let shoes = rig.skeleton(&stance.pose, 0.0, 0.0).shoe;
    shoes.map(|shoe| stance.place.world.then(&shoe).origin)
}

fn gaps(rig: &PlushRigSpec, stance: &Stance, ground: &dyn Ground) -> [[f32; 3]; 2] {
    let contact = rig.hip_joint[1] + rig.knee[1] + rig.ankle[1];
    shoes(rig, stance)
        .map(|[x, y, z]| [-HAIR, 0.0, HAIR].map(|hair| y - ground.at(x, z + hair).height - contact))
}

fn stands(gaps: &[f32; 3]) -> bool {
    gaps.iter().any(|gap| gap.abs() < 1e-3)
}

fn towards() -> impl Strategy<Value = Option<[f32; 2]>> {
    prop::option::weighted(0.7, prop::array::uniform2(-3.0_f32..3.0))
}

fn ground(rise: f32, on_stairs: bool) -> impl Ground {
    let slope = move |z| (rise * z, [0.0, rise]);
    let stairs = move |z: f32| (TREAD * rise.abs() * (z / TREAD).floor(), [0.0; 2]);
    SurfaceQuery::new(move |_, z| if on_stairs { stairs(z) } else { slope(z) })
}

fn own(is_standard: bool, rig: PlushRigSpec) -> PlushRigSpec {
    if is_standard { standard_rig() } else { rig }
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_foot_stays_planted_and_none_sinks_however_a_toy_goes_over_stairs_and_slopes(
        rise in -0.27_f32..0.27,
        [on_stairs, is_standard] in prop::array::uniform2(any::<bool>()),
        at in prop::array::uniform2(-0.3_f32..0.3),
        heading in -3.0_f32..3.0,
        stride in 0.08_f32..0.25,
        acts in prop::collection::vec((towards(), activity(), expression(), 1_u8..120), 1..5),
        dt in 0.005_f32..0.04,
    ) {
        let ground = ground(rise, on_stairs);
        let Figure { mut gait, rig } = figure()?;
        gait.stride_length = stride;
        let rig = own(is_standard, rig);
        let mut walker = FootedWalker::new(&rig, gait, at, heading);
        for (towards, activity, expression, steps) in acts {
            for _ in 0..steps {
                let stance = walker.step(dt, towards, activity, expression, &ground);
                let gaps = gaps(&rig, &stance, &ground);
                let is_out = |gaps: &[f32; 3]| gaps.iter().any(|gap| *gap > -1e-3);
                let is_well = gaps.iter().any(stands) && gaps.iter().all(is_out);
                prop_assert!(is_well || activity == Activity::Sleep, "{activity:?}: {gaps:?}");
            }
        }
    }

    #[test]
    fn a_toy_that_wakes_gets_up_smoothly_with_both_feet_down_in_place_and_then_goes(
        rise in -0.27_f32..0.27,
        [on_stairs, is_standard] in prop::array::uniform2(any::<bool>()),
        at in prop::array::uniform2(-0.3_f32..0.3),
        heading in -3.0_f32..3.0,
        [glide, towards] in prop::array::uniform2(towards()),
        wakes_to in activity().prop_filter("it wakes", |to| *to != Activity::Sleep),
        dt in 0.005_f32..0.04,
    ) {
        let ground = ground(rise, on_stairs);
        let Figure { gait, rig } = figure()?;
        let rig = own(is_standard, rig);
        let mut walker = FootedWalker::new(&rig, gait, at, heading);
        let mut step = |towards, activity, dt| {
            let now = walker.step(dt, towards, activity, Expression::Neutral, &ground);
            (now.place.world.origin[1] + now.pose.y, walker.pose().y, now)
        };
        let (mut hips, mut y, asleep) = step(glide, Activity::Sleep, 1.0);
        let mut stood = None;
        for _ in 0..60 {
            let (now_hips, now_y, now) = step(towards, wakes_to, dt);
            if towards.is_some() && now_y > LOW {
                break;
            }
            prop_assert_eq!((now.arrived, now.speed), (towards.is_none(), 0.0));
            prop_assert_eq!(now.place.world.rotation, asleep.place.world.rotation);
            prop_assert!(gaps(&rig, &now, &ground).iter().all(stands), "a foot is off");
            let feet = shoes(&rig, &now);
            for ([x, _, z], [own_x, _, own_z]) in feet.into_iter().zip(*stood.get_or_insert(feet)) {
                prop_assert!((x - own_x).hypot(z - own_z) < 1e-3, "a foot slides");
            }
            let (moved, own, eased) = (now_hips - hips, now_y - y, 0.5 * dt + 5e-4);
            prop_assert!(moved > own.min(0.0) - eased && moved < own.max(0.0) + eased, "{moved}");
            (hips, y) = (now_hips, now_y);
        }
        let [x, _, z] = asleep.place.world.origin;
        let is_far = towards.is_some_and(|[to_x, to_z]| (to_x - x).hypot(to_z - z) > 0.03);
        prop_assert_eq!((0..50).any(|_| step(towards, wakes_to, 0.03).2.speed > 0.0), is_far);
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
