use loom_render::Vec3;
use plushspec::rig::{Frame, euler};
use proptest::prelude::*;

use crate::gesture::tests::any::{config, expression, point, pose};
use crate::{BodyShape, Idle, Look, articulate, frame_mat4, standard_rig};

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_frame_and_its_matrix_take_a_point_to_the_same_place(
        [x, y, z] in prop::array::uniform3(-180.0_f32..180.0),
        origin in prop::array::uniform3(-3.0_f32..3.0),
        s in 0.1_f32..4.0,
        at in point(1.0),
    ) {
        let frame = Frame { rotation: euler(x, y, z), origin, s };
        let there = frame_mat4(&frame).transform_point3(at);
        prop_assert!(there.distance(Vec3::from(frame.apply(at.into()))) < 1e-5);
    }

    #[test]
    fn a_figure_of_any_pose_is_whole_and_the_standard_shape(
        pose in pose(),
        expression in expression(),
        [seconds, phase, wing_spread] in prop::array::uniform3(0.0_f32..5.0),
        ear_bounce in -0.1_f32..0.1,
    ) {
        let idle = Idle::sample(seconds, phase);
        let own = articulate(&standard_rig(), &pose, expression, idle, ear_bounce);
        let look = Look { face: expression.face(), idle, ear_bounce, wing_spread };
        prop_assert_eq!(&own, &BodyShape::standard().articulate(&pose, &look));
        let sound = own.parts.iter().filter(|part| part.local.is_finite() && part.size.min_element() > 0.0);
        prop_assert!(sound.count() == own.parts.len() && own.parts.len() >= 20);
        prop_assert!(own.carry_socket.is_finite() && own.tool_socket.is_finite());
    }
}
