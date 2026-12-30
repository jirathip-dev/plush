use loom_render::Vec3;
use plushspec::PlushRigPose;
use proptest::prelude::*;
use proptest::sample::select;

use crate::gesture::tests::any::{config, feet, lowest, no_jump, pose, species, steps};
use crate::{Expression, Idle, Look, PartSlot, Reaction, portrait_pose};

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_reaction_moves_smoothly_on_the_ground_and_leaves_eyes_and_view(
        own in species(),
        reaction in select(&Reaction::ALL[..]),
        mut base in pose(),
        view in -60.0_f32..60.0,
        bend in 0.0_f32..=1.0,
        out in -14.0_f32..=4.0,
    ) {
        (base.view, base.lie.0, base.knee_l, base.leg_l) = (view, false, 24.0 * bend, [-14.0 * bend, out]);
        let shape = own.shape();
        let shown = |pose: &PlushRigPose, breath| {
            let idle = Idle { breath, ..Idle::default() };
            shape.articulate(pose, &Look { idle, ..Look::default() })
        };
        let at = |t| reaction.sample(&shape, &base, t);
        let floor = lowest(&shown(&base, 0.0), |_| true).min(0.0) - 2e-3;
        let (last, stood) = (at(1.0), feet(&shape, &base));
        let mut was = (shown(&at(0.0), 1.0), feet(&shape, &at(0.0)));
        for t in steps() {
            let pose = at(t);
            prop_assert_eq!((&pose.eyes, pose.view), (&base.eyes, base.view));
            let now = (shown(&pose, 1.0), feet(&shape, &pose));
            prop_assert!(no_jump(&now.0, &was.0), "{reaction:?} jumps at {t}");
            let apart = |feet: [Vec3; 2]| now.1[0].distance(feet[0]).max(now.1[1].distance(feet[1]));
            prop_assert!(apart(was.1) < 0.03, "{reaction:?} steps at {t}");
            prop_assert!(reaction != Reaction::Dodge || apart(stood) < 2e-3);
            prop_assert!(lowest(&now.0, |_| true) >= floor, "{reaction:?} sinks at {t}");
            was = now;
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
