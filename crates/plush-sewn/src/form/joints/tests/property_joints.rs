use super::any::{look, pose};
use super::*;
use crate::count::tests::any::config;
use proptest::prelude::*;

proptest! {
    #![proptest_config(config())]

    #[test]
    fn no_pose_or_look_tears_or_flattens_a_bone(pose in pose(), look in look()) {
        let own = of(&pose, &look);
        prop_assert_eq!(own.at.len(), BONES);
        for bone in &own.at {
            let size = bone.determinant();
            prop_assert!(bone.is_finite() && (0.97..1.03).contains(&size), "{size}");
        }
        prop_assert!(own.stand.is_finite());
    }

    #[test]
    fn a_palette_has_a_whole_joint_for_every_slot(pose in pose(), look in look()) {
        let palette = of(&pose, &look).palette(&Frames::rest(&pattern()));
        prop_assert_eq!(palette.len(), BODY);
        let least = (1.0 - DRAWN).powi(3) - 0.01;
        for joint in palette {
            let size = joint.determinant();
            prop_assert!(joint.is_finite() && (least..1.04).contains(&size), "{size}");
        }
    }

    #[test]
    fn a_pose_goes_along_with_the_whole_toy(pose in pose(), up in -2.0_f32..2.0) {
        let look = Look::default();
        let was = of(&pose, &look);
        let now = of(&PlushRigPose { y: pose.y + up, ..pose }, &look);
        for (was, now) in was.at.iter().zip(&now.at) {
            let lifted = Mat4::from_translation(Vec3::Y * up) * *was;
            prop_assert!(now.abs_diff_eq(lifted, 1e-4), "{lifted} {now}");
        }
    }
}
