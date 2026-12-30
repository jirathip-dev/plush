use loom_render::Vec3;
use proptest::prelude::*;

use crate::gesture::tests::any::{config, expression, species};
use crate::{Look, PartSlot, Portrait, Reaction, portrait_pose};

fn picture(shot: &Portrait, at: Vec3, aspect: f32) -> f32 {
    let back = (shot.eye - shot.target).normalize();
    let right = Vec3::Y.cross(back).normalize();
    let from = at - shot.eye;
    let half = -from.dot(back) * (shot.fov_y * 0.5).tan();
    let [x, y] = [from.dot(right) / aspect, from.dot(back.cross(right))].map(f32::abs);
    x.max(y) / half.max(0.0)
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_portrait_fits_the_head_ears_and_shoulders_and_little_more(
        own in species(),
        expression in expression(),
        view in -180.0_f32..180.0,
        fell in prop::option::of(0.0_f32..1.0),
        fov_y in 0.2_f32..1.2,
        aspect in 0.4_f32..2.5,
    ) {
        let shape = own.shape();
        let mut pose = portrait_pose(expression);
        pose.view = view;
        if let Some(t) = fell {
            pose = Reaction::Knockdown.sample(&shape, &pose, t);
        }
        let shot = Portrait::of(&shape, &pose, fov_y, aspect);
        let drawn = shape.articulate(&pose, &Look::default()).parts;
        let shown = |slot| matches!(slot, PartSlot::Head | PartSlot::EarOuter);
        let tips = drawn.iter().filter(|part| shown(part.slot)).flat_map(|part| {
            let ways = [Vec3::X, Vec3::Y, Vec3::Z].into_iter().flat_map(|way| [way, -way]);
            ways.map(|way| part.local.transform_point3(way * part.size * 0.5))
        });
        let arms = shape.rig.skeleton(&pose, 0.0, 0.0).arm.map(|arm| Vec3::from(arm.origin));
        let widest = tips.chain(arms).map(|at| picture(&shot, at, aspect)).fold(0.0, f32::max);
        prop_assert!((0.4..1.0).contains(&widest), "{own:?} fills {widest}");
    }
}
