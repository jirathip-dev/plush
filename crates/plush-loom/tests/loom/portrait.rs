use loom_render::{Mat4, Vec3};
use plush_loom::{Portrait, Species, portrait_pose};
use plushspec::PlushRigPose;

use crate::articulation::EXPRESSIONS;

fn picture(shot: &Portrait, at: Vec3, aspect: f32) -> [f32; 2] {
    let back = (shot.eye - shot.target).normalize();
    let right = Vec3::Y.cross(back).normalize();
    let from = at - shot.eye;
    let depth = -from.dot(back) * (shot.fov_y * 0.5).tan();
    assert!(depth > 0.0, "{at} is behind the camera");
    [
        from.dot(right) / (depth * aspect),
        from.dot(back.cross(right)) / depth,
    ]
}

#[test]
fn a_portrait_leaves_the_feet_out_faces_the_figure_and_guards_bad_input() {
    let shape = Species::Standard.shape();
    let pose = portrait_pose(EXPRESSIONS[0]);
    let shot = Portrait::of(&shape, &pose, 0.5, 1.0);
    let foot = shape.rig.skeleton(&pose, 0.0, 0.0).shoe[0].origin;
    assert!(picture(&shot, Vec3::from(foot), 1.0)[1] < -1.0);
    assert!(shot.eye.z > 1.0);
    assert_eq!(Portrait::of(&shape, &pose, f32::NAN, f32::INFINITY), shot);
    let turned = PlushRigPose {
        view: 90.0,
        ..pose.clone()
    };
    let eye = Portrait::of(&shape, &turned, 0.5, 1.0).eye;
    let around = Mat4::from_rotation_y(std::f32::consts::FRAC_PI_2);
    assert!(eye.distance(around.transform_point3(shot.eye)) < 0.05);
}
