use loom_render::{Mat4, Vec3};
use proptest::prelude::*;

use crate::gesture::tests::any::{config, point};
use crate::leg::{Detour, end, reach, straight};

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

    #[test]
    fn a_foot_is_led_past_its_hip_only_where_the_leg_cannot_reach(
        ends in prop::array::uniform2(point(0.34)),
        share in 0.0_f32..=1.0,
    ) {
        const LEG: f32 = 0.34;
        let [from, to] = ends;
        let path = |t: f32| (t, from.lerp(to, t));
        let led = |t: f32| from.lerp(to, t) + Detour::of(LEG, path).at(t);
        let gap = |at: Vec3| at.y.hypot(at.z);
        let missed = |at: Vec3| {
            let [thigh, shin] = [Vec3::NEG_Y * LEG * 0.5; 2];
            let [pitch, roll, knee] = reach(thigh, shin, at, 1.0);
            let turn = Mat4::from_rotation_x(pitch) * Mat4::from_rotation_z(roll);
            turn.transform_point3(end(thigh, shin, knee)).distance(at)
        };
        prop_assert!(led(0.0).distance(from) < 1e-6 && led(1.0).distance(to) < 1e-6);
        let looks = (1..32_u8).map(|look| f32::from(look) / 32.0);
        let near = looks.min_by(|a, b| gap(path(*a).1).total_cmp(&gap(path(*b).1)));
        let near = near.unwrap_or(0.5);
        let at = path(near).1;
        let around = [-5e-3, 5e-3].map(|x| at + Vec3::X * x);
        if around.iter().all(|at| at.length() < LEG && missed(*at) < 1e-4) {
            prop_assert!(Detour::of(LEG, path).at(share).length() < 1e-2);
        }
        let in_reach = at.length().max(led(near).length()) < LEG;
        if (0.35..0.65).contains(&near) && in_reach && missed(at) > 1e-3 {
            prop_assert!(missed(led(near)) < 1e-3, "{} at {}", missed(led(near)), led(near));
            prop_assert!(gap(led(near)) > 0.3 * LEG - 1e-4, "{}", led(near));
        }
        let hop = led(share).distance(led((share + 1e-3).min(1.0)));
        prop_assert!(hop < 5e-3, "{hop} at {share}");
    }
}
