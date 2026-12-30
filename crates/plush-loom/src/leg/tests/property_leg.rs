use loom_render::{Mat4, Vec3};
use proptest::prelude::*;

use crate::gesture::tests::any::{config, point};
use crate::leg::{end, reach, straight};

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_reachable_aim_is_met_from_either_knee_side_and_a_far_one_straight(
        [thigh, shin] in prop::array::uniform2((0.1_f32..0.4, -0.03_f32..0.03)),
        pitch in -1.2_f32..1.2,
        roll in -0.5_f32..0.5,
        fold in 0.1_f32..1.4,
        bend in prop::sample::select(vec![-1.0_f32, 1.0]),
        way in point(1.0),
    ) {
        let [thigh, shin] = [thigh, shin].map(|(long, ahead)| Vec3::new(0.0, -long, ahead));
        let leg = |[pitch, roll, knee]: [f32; 3]| {
            let turn = Mat4::from_rotation_x(pitch) * Mat4::from_rotation_z(roll);
            turn.transform_point3(end(thigh, shin, knee))
        };
        let aim = leg([pitch, roll, straight(thigh, shin) + fold]);
        let own = reach(thigh, shin, aim, bend);
        let too_far_aside = bend < 0.0 && aim.x.abs() > end(thigh, shin, own[2]).y.abs();
        prop_assert!(too_far_aside || leg(own).distance(aim) < 1e-3, "{:?} for {aim}", leg(own));
        prop_assert!((own[2] - straight(thigh, shin)) * bend > 0.0);
        let far = reach(thigh, shin, way.normalize_or(Vec3::Y) * 9.0, bend);
        prop_assert!((far[2] - straight(thigh, shin)).abs() < 1e-3);
        prop_assert!(leg(far).is_finite());
    }
}
