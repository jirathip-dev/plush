use loom_render::{Mat4, Vec3};
use plush_loom::{Look, PartSlot, Portrait, Reaction, Species, portrait_pose};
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

fn frames_the_bust(species: Species, pose: &PlushRigPose, aspect: f32) {
    let shape = species.shape();
    let shot = Portrait::of(&shape, pose, 0.6, aspect);
    let frame = shape.articulate(pose, &Look::default());
    let mut widest = 0.0_f32;
    for part in &frame.parts {
        let head = matches!(part.slot, PartSlot::Head | PartSlot::EarOuter);
        for corner in [Vec3::X, Vec3::Y, Vec3::Z]
            .into_iter()
            .flat_map(|a| [a, -a])
        {
            let tip = part.local.transform_point3(corner * part.size * 0.5);
            let [x, y] = picture(&shot, tip, aspect).map(f32::abs);
            if head {
                assert!(x < 1.0 && y < 1.0, "{species:?} {:?} at {x} {y}", part.slot);
                widest = widest.max(x).max(y);
            }
        }
    }
    assert!(widest > 0.6, "{species:?} is small: {widest}");
    for arm in shape.rig.skeleton(pose, 0.0, 0.0).arm {
        let [x, y] = picture(&shot, Vec3::from(arm.origin), aspect).map(f32::abs);
        assert!(x < 1.0 && y < 1.0, "{species:?} shoulder at {x} {y}");
    }
}

#[test]
fn a_portrait_fits_the_head_ears_and_shoulders_of_every_species() {
    for species in Species::ALL {
        for expression in EXPRESSIONS {
            frames_the_bust(species, &portrait_pose(expression), 1.0);
        }
        let mut turned = portrait_pose(EXPRESSIONS[0]);
        turned.view = 140.0;
        frames_the_bust(species, &turned, 0.6);
        let down = Reaction::Knockdown.sample(&species.shape(), &turned, 1.0);
        frames_the_bust(species, &down, 1.6);
    }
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
