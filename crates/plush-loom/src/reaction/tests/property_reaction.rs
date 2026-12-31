use loom_render::Vec3;
use plushspec::walk::{Feet, Walk, Walker};
use plushspec::{PlushGait, PlushRigPose};
use proptest::prelude::*;
use proptest::sample::select;

use crate::gesture::tests::any::{config, feet, figure, lowest, no_jump, pose, species, steps};
use crate::reaction::curve;
use crate::{
    Activity, BodyShape, Expression, FootedWalker, Idle, Look, PartSlot, Reaction, SurfaceQuery,
    portrait_pose,
};

const SITS: f32 = -0.1;

#[derive(Clone, Debug)]
struct Trip {
    runs: f32,
    ticks: [u8; 2],
    turn: Option<f32>,
    rise: f32,
}

fn trip() -> impl Strategy<Value = Trip> {
    let turn = prop::option::weighted(0.8, -1.6_f32..1.6);
    let all = (0.0_f32..1.0, [0..60_u8, 0..12], turn, -0.2_f32..0.2);
    all.prop_map(|(runs, ticks, turn, rise)| Trip {
        runs,
        ticks,
        turn,
        rise,
    })
}

fn bent(knees: [f32; 2], thighs: [f32; 2], out: f32, pose: PlushRigPose) -> PlushRigPose {
    let ([knee_l, knee_r], [left, right]) = (knees, thighs);
    let (leg_l, leg_r) = ([left, out], [right, -out]);
    PlushRigPose {
        knee_l,
        knee_r,
        leg_l,
        leg_r,
        ..pose
    }
}

fn gait(runs: f32) -> Result<PlushGait, TestCaseError> {
    Ok(PlushGait {
        stride_length: 0.20 + 0.10 * runs,
        step_height: 0.10 + 0.04 * runs,
        pace: 0.62 + 0.78 * runs,
        ..figure()?.gait
    })
}

fn gone(
    trip: &Trip,
    shape: &BodyShape,
    pose: &PlushRigPose,
) -> Result<PlushRigPose, TestCaseError> {
    let ([ahead, after], rise) = (trip.ticks, trip.rise);
    let turn = trip.turn.filter(|_| pose.y > SITS);
    let ground = SurfaceQuery::new(|_, z| (rise * z, [0.0, rise]));
    let mut walker = Walker::new(&shape.rig, gait(trip.runs)?, [0.0; 2], 0.0);
    let mut now = pose.clone();
    for tick in 0..=ahead + after {
        let way = if tick < ahead { Some(0.0) } else { turn };
        let towards = way.map(|way| [90.0 * way.sin(), 90.0 * way.cos()]);
        let walk = Walk {
            towards,
            pose,
            feet: Feet::Placed,
        };
        now = walker.step(1.0 / 30.0, &walk, &ground).pose;
    }
    Ok(now)
}

fn turned(
    shape: &BodyShape,
    [runs, rise, dt]: [f32; 3],
    on_stairs: bool,
    turns: &[([f32; 2], u8)],
) -> Result<PlushRigPose, TestCaseError> {
    let (step, slope) = if on_stairs {
        (0.3 * rise, 0.0)
    } else {
        (0.0, rise)
    };
    let height = |z: f32| step * (z / 0.3).floor() + slope * z;
    let ground = SurfaceQuery::new(|_, z| (height(z), [0.0, slope]));
    let mut walker = FootedWalker::new(&shape.rig, gait(runs)?, [0.0, 0.1], 0.0);
    let ticks = turns
        .iter()
        .flat_map(|(to, ticks)| (0..*ticks).map(|_| Some(*to)));
    let steps = ticks.map(|to| {
        walker
            .step(dt, to, Activity::Walk, Expression::Neutral, &ground)
            .pose
    });
    steps.last().ok_or_else(|| TestCaseError::reject("no step"))
}

fn snap(hips: impl Fn(f32) -> f32, [mut from, mut to]: [f32; 2]) -> f32 {
    let far = |a: f32, b: f32| (hips(a) - hips(b)).abs();
    if far(from, to) < 4e-3 {
        return 0.0;
    }
    for _ in 0..9 {
        let half = f32::midpoint(from, to);
        if far(from, half) > far(half, to) {
            to = half;
        } else {
            from = half;
        }
    }
    far(from, to)
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn the_height_of_the_legs_rises_and_falls_at_a_limited_rate_however_their_need_jumps(
        needs in prop::collection::vec(prop_oneof![Just(0.0_f32), 0.0_f32..0.2], 12),
        most in 1e-3_f32..0.02,
        [own, on] in [0.0_f32..11.0, 0.0_f32..1.0],
    ) {
        let needs: Vec<_> = (0..12_u8).map(f32::from).zip(needs).collect();
        let at = |own| curve(&needs, most, own);
        let moved = (at(own + on) - at(own)).abs();
        prop_assert!(moved <= on * most + 1e-5, "{moved} in {on} at {own}");
        let near = needs.iter().filter(|(moment, _)| (moment - own).abs() < 1.0);
        for (moment, need) in near {
            prop_assert!(at(own) >= need - 1e-6, "{} is under {need} of {moment}", at(own));
        }
    }

    #[test]
    fn a_reaction_moves_smoothly_after_repeated_running_turns_on_flat_ground_stairs_and_slopes(
        own in species(),
        reaction in select(&Reaction::ALL[..]),
        runs in prop_oneof![Just(1.0_f32), 0.0_f32..1.0],
        rise in prop_oneof![Just(0.0_f32), -0.34_f32..0.34],
        dt in 0.015_f32..0.034,
        on_stairs in any::<bool>(),
        turns in prop::collection::vec((prop::array::uniform2(-3.0_f32..3.0), 1_u8..35), 1..5),
    ) {
        let shape = own.shape();
        let base = turned(&shape, [runs, rise, dt], on_stairs, &turns)?;
        let shown = |pose: &PlushRigPose| shape.articulate(pose, &Look::default());
        let floor = lowest(&shown(&base), |_| true).min(0.0) - 2e-3;
        let stood = feet(&shape, &base);
        let apart = |now: [Vec3; 2], was: [Vec3; 2]| {
            now[0].distance(was[0]).max(now[1].distance(was[1]))
        };
        let hips = |t| reaction.sample(&shape, &base, t).y;
        let mut was = reaction.sample(&shape, &base, 0.0);
        for t in steps() {
            let now = reaction.sample(&shape, &base, t);
            let snap = snap(hips, [(t - 0.005).max(0.0), t]);
            prop_assert!(snap < 1e-3, "{reaction:?} snaps by {snap} before {t}");
            let (stands, step) = (feet(&shape, &now), apart(feet(&shape, &now), feet(&shape, &was)));
            prop_assert!((now.y - was.y).abs() < 0.02, "{reaction:?} hops at {t}");
            prop_assert!(step < 0.03, "{reaction:?} steps {step} at {t}");
            prop_assert!(no_jump(&shown(&now), &shown(&was)), "{reaction:?} jumps at {t}");
            prop_assert!(lowest(&shown(&now), |_| true) >= floor, "{reaction:?} sinks at {t}");
            prop_assert!(reaction != Reaction::Dodge || apart(stands, stood) < 2e-3);
            was = now;
        }
    }

    #[test]
    fn a_reaction_moves_smoothly_on_the_ground_and_leaves_eyes_and_view(
        own in species(),
        reaction in select(&Reaction::ALL[..]),
        mut base in pose(),
        view in -60.0_f32..60.0,
        trip in prop::option::of(trip()),
        knees in prop::array::uniform2(0.0_f32..=40.0),
        thighs in prop::array::uniform2(-14.0_f32..=14.0),
        out in -14.0_f32..=4.0,
    ) {
        let shape = own.shape();
        (base.view, base.lie.0) = (view, false);
        base = match &trip {
            Some(trip) => gone(trip, &shape, &base)?,
            None => bent(knees, thighs, out, base),
        };
        let shown = |pose: &PlushRigPose, breath| {
            let idle = Idle { breath, ..Idle::default() };
            shape.articulate(pose, &Look { idle, ..Look::default() })
        };
        let at = |t| reaction.sample(&shape, &base, t);
        let floor = lowest(&shown(&base, 0.0), |_| true).min(0.0) - 2e-3;
        let (last, stood) = (at(1.0), feet(&shape, &base));
        let mut was = (shown(&at(0.0), 1.0), feet(&shape, &at(0.0)));
        let mut high = at(0.0).y;
        for t in steps() {
            let pose = at(t);
            prop_assert_eq!((&pose.eyes, pose.view), (&base.eyes, base.view));
            let now = (shown(&pose, 1.0), feet(&shape, &pose));
            prop_assert!(no_jump(&now.0, &was.0), "{reaction:?} jumps at {t}");
            let apart = |feet: [Vec3; 2]| now.1[0].distance(feet[0]).max(now.1[1].distance(feet[1]));
            prop_assert!(apart(was.1) < 0.03, "{reaction:?} steps at {t}");
            prop_assert!(reaction != Reaction::Dodge || apart(stood) < 2e-3);
            prop_assert!(lowest(&now.0, |_| true) >= floor, "{reaction:?} sinks at {t}");
            prop_assert!((pose.y - high).abs() < 0.04, "{reaction:?} hops at {t}");
            (was, high) = (now, pose.y);
        }
        prop_assert_eq!((at(-3.0), at(3.0), at(f32::NAN)), (at(0.0), last.clone(), at(0.0)));
        prop_assert_eq!(last != base, reaction.holds());
        let down = Reaction::Knockdown.sample(&shape, &base, 1.0);
        let joins = matches!(reaction, Reaction::Downed | Reaction::GetUp);
        prop_assert_eq!(&at(0.0), if joins { &down } else { &base });
        prop_assert!(reaction != Reaction::Downed || (last == down && at(0.5) != down));
        let mut lying = base.clone();
        lying.lie.0 = true;
        prop_assert_eq!(reaction.sample(&shape, &lying, 0.5), lying);
        if reaction.holds() {
            let held = shown(&last, 1.0);
            let upright = shown(&portrait_pose(Expression::Neutral), 0.0);
            let body = lowest(&held, |slot| !matches!(slot, PartSlot::Leg | PartSlot::Foot));
            let soles = lowest(&held, |slot| slot == PartSlot::Foot);
            prop_assert!((-1e-3..0.045).contains(&body), "{own:?} {reaction:?} {body}");
            prop_assert!((-2e-3..0.02).contains(&soles), "{own:?} soles at {soles}");
            prop_assert!(held.head_top.y < upright.head_top.y - 0.2);
        }
    }
}
