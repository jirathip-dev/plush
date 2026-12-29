use super::*;
use crate::count::tests::any::config;
use crate::form::joints::tests::any::{look, pose};
use proptest::prelude::*;

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_joint_moves_alone_as_in_the_palette_in_any_pose(
        pose in pose(),
        look in look(),
    ) {
        let pattern = Build::default().pattern(Fabric::VELVET.dyed([0.5; 3]));
        let rest = Frames::rest(&pattern);
        let now = Frames::of(&pattern, &pose, &look);
        for (slot, whole) in now.palette(&rest).into_iter().enumerate() {
            if let Some(part) = Part::of(slot) {
                prop_assert_eq!(whole, now.moved(&rest, part), "{:?}", part);
            }
        }
    }
}
