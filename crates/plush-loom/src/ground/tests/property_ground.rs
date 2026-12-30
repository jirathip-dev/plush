use loom_render::Vec3;
use proptest::prelude::*;

use crate::articulated::PartSlot;
use crate::gesture::tests::any::{config, feet, lowest, point, pose, species};
use crate::{BodyShape, Look, Posture};

proptest! {
    #![proptest_config(config())]

    #[test]
    fn held_ankles_stay_where_they_stand_however_the_body_moves(
        own in species(),
        mut base in pose(),
        [ahead, aside] in prop::array::uniform2(-0.06_f32..0.06),
        lower in 0.03_f32..0.1,
        turn in prop::array::uniform3(-20.0_f32..20.0),
    ) {
        let shape = own.shape();
        (base.view, base.lie.0) = (0.0, false);
        let mut posture = Posture::standing(&shape, &base);
        let [left, right] = &mut posture.ankles;
        left.at += Vec3::new(aside, 0.0, ahead);
        right.at += Vec3::new(ahead, 0.0, aside);
        let ankles = posture.ankles;
        posture.pose.y -= lower;
        [posture.pose.arm_l[0], posture.pose.head[0], posture.pose.tail] = turn;
        let now = posture.grounded(&shape);
        for (held, now) in ankles.iter().zip(feet(&shape, &now)) {
            prop_assert!(held.at.distance(now) < 2e-3, "{} went to {now}", held.at);
        }
        let pitched = ankles.map(|own| own.pitch.to_bits());
        prop_assert_eq!([now.ankle_l, now.ankle_r].map(f32::to_bits), pitched);
    }

    #[test]
    fn a_body_sunk_whole_lies_on_the_ground(
        own in species(),
        mut base in pose(),
        turn in point(80.0),
    ) {
        let shape: BodyShape = own.shape();
        base.lie.0 = false;
        [base.lean, base.head[0], base.head[1]] = turn.into();
        let posture = Posture { sink: 1.0, ..Posture::standing(&shape, &base) };
        let frame = shape.articulate(&posture.grounded(&shape), &Look::default());
        let body = lowest(&frame, |slot| !matches!(slot, PartSlot::Leg | PartSlot::Foot));
        prop_assert!((-1e-4..0.13).contains(&body), "{own:?} at {body}");
    }
}
