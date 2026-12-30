use std::f32::consts::TAU;

use proptest::prelude::*;

use crate::gesture::tests::any::{activity, config, expression};
use crate::{Expression, activity_pose, portrait_pose};

proptest! {
    #![proptest_config(config())]

    #[test]
    fn an_expression_changes_only_eyes_and_mouth_and_an_activity_repeats(
        activity in activity(),
        expression in expression(),
        phase in 0.0_f32..TAU,
    ) {
        let mut own = activity_pose(activity, Expression::Neutral, phase);
        let told = activity_pose(activity, expression, phase);
        let later = activity_pose(activity, expression, phase + TAU);
        prop_assert!((later.y - told.y).abs() < 1e-3 && (later.arm_r[0] - told.arm_r[0]).abs() < 1e-3);
        let face = portrait_pose(expression);
        if own.eyes == "open" {
            own.eyes = face.eyes;
        }
        own.mouth.0 |= face.mouth.0;
        prop_assert_eq!(told, own);
    }
}
