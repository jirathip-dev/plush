use super::*;
use crate::math::{length, sub};
use crate::tests::cycles::config;
use crate::tests::{fail, neutral, pose, vec3};
use proptest::prelude::*;

fn mirrored(mut pose: PlushRigPose) -> PlushRigPose {
    let across = |[swing, out]: [f32; 2]| [swing, -out];
    (pose.arm_l, pose.arm_r) = (across(pose.arm_r), across(pose.arm_l));
    (pose.leg_l, pose.leg_r) = (across(pose.leg_r), across(pose.leg_l));
    (pose.elbow_l, pose.elbow_r) = (pose.elbow_r, pose.elbow_l);
    (pose.knee_l, pose.knee_r) = (pose.knee_r, pose.knee_l);
    (pose.ankle_l, pose.ankle_r) = (pose.ankle_r, pose.ankle_l);
    let [nod, turn, tilt] = pose.head;
    pose.head = [nod, -turn, -tilt];
    (pose.view, pose.roll) = (-pose.view, -pose.roll);
    pose
}

fn places(sk: &PlushRigSkeleton, p: V3, swapped: bool) -> Vec<V3> {
    let mut all = vec![sk.hips.apply(p), sk.head.apply(p)];
    all.extend(sk.tail.map(|[x, y, z, _]| [x, y, z]));
    let bones = [sk.arm, sk.fore, sk.leg, sk.shin, sk.shoe];
    let mut sides = bones.map(|own| own.map(|bone| bone.apply(p))).to_vec();
    sides.extend([sk.arm_root, sk.paw]);
    for [left, right] in sides {
        all.extend(if swapped {
            [right, left]
        } else {
            [left, right]
        });
    }
    all
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn no_pose_makes_a_bone_longer(
        pose in pose(),
        lies in any::<bool>(),
        [yaw, pitch] in prop::array::uniform2(-3.0_f32..3.0),
    ) {
        let rig = neutral().map_err(fail)?.rig;
        let mut pose = pose;
        pose.lie.0 = lies;
        let sk = rig.skeleton(&pose, yaw, pitch);
        let [arm, fore, leg, shin, shoe] =
            [sk.arm, sk.fore, sk.leg, sk.shin, sk.shoe].map(|own| own.map(|bone| bone.origin));
        let mut bones = vec![(sk.hips.origin, sk.head.origin, length(rig.head))];
        for (from, to, long) in [
            ([sk.hips.origin; 2], arm, length(rig.shoulder)),
            (arm, fore, rig.upper_arm),
            (arm, sk.arm_root, length(rig.arm_root)),
            (fore, sk.paw, rig.forearm),
            (leg, shin, length(rig.knee)),
            (shin, shoe, length(rig.ankle)),
        ] {
            bones.extend(from.into_iter().zip(to).map(|(from, to)| (from, to, long)));
        }
        for (from, to, long) in bones {
            let own = length(sub(to, from));
            prop_assert!((own - long).abs() < 1e-5, "{own} not {long}");
        }
    }

    #[test]
    fn a_pose_turned_left_to_right_is_the_mirror_image(pose in pose(), at in vec3(0.5)) {
        let rig = neutral().map_err(fail)?.rig;
        let own = places(&rig.skeleton(&pose, 0.0, 0.0), at, true);
        let across = |[x, y, z]: V3| [-x, y, z];
        let other = places(&rig.skeleton(&mirrored(pose), 0.0, 0.0), across(at), false);
        for (own, other) in own.into_iter().zip(other) {
            prop_assert!(length(sub(across(own), other)) < 1e-5, "{own:?} {other:?}");
        }
    }
}
