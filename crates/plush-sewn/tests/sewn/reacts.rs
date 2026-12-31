use loom_render::Vec3;
use plush_loom::{BodyShape, Reaction};
use plush_sewn::Pattern;
use plush_sewn::toy::Stride;
use plushspec::PlushRigPose;

use super::{idle, plain, toys};

const NEAR: f32 = 2e-3;
const HOPS: f32 = 0.2;

fn strides(pattern: &Pattern) -> Vec<(String, PlushRigPose)> {
    let (stride, base) = (Stride::of(pattern), idle());
    let mut all = vec![("stands".to_owned(), base.clone())];
    for eighth in 0..8_u8 {
        let part = f32::from(eighth) / 4.0;
        let walk = stride.pose(&base, stride.step * part, 1.0);
        let run = stride.run(&base, stride.leap() * part, 1.0);
        all.push((format!("walks {part}"), walk));
        all.push((format!("runs {part}"), run));
    }
    all
}

fn lowest(shape: &BodyShape, pose: &PlushRigPose) -> f32 {
    let parts = shape.articulate(pose, &plain()).parts;
    let low = parts.iter().map(|part| {
        let reach = part.local.transpose().transform_vector3(Vec3::Y) * part.size * 0.5;
        part.local.w_axis.y - reach.length()
    });
    low.fold(f32::INFINITY, f32::min)
}

fn feet(shape: &BodyShape, pose: &PlushRigPose) -> [Vec3; 2] {
    let shoes = shape.rig.skeleton(pose, 0.0, 0.0).shoe;
    shoes.map(|shoe| Vec3::from(shoe.origin))
}

#[test]
fn no_reaction_pushes_a_toy_into_the_ground_from_any_moment_of_its_walk_or_run() {
    for (name, pattern) in toys::all() {
        let shape = pattern.shape();
        for (start, base) in strides(&pattern) {
            let floor = lowest(&shape, &base).min(0.0) - NEAR;
            let stood = feet(&shape, &base);
            for reaction in Reaction::ALL {
                let mut was = reaction.sample(&shape, &base, 0.0).y;
                for step in 0..=100_u8 {
                    let t = f32::from(step) / 100.0;
                    let told = format!("{name} {start}, {reaction:?} at {t}");
                    let pose = reaction.sample(&shape, &base, t);
                    let low = lowest(&shape, &pose);
                    assert!(low >= floor, "{told}: {low} is under {floor}");
                    let hop = (pose.y - was).abs() / shape.leg_length();
                    assert!(hop < HOPS, "{told}: the hips hop by {hop} of a leg");
                    let mut feet = feet(&shape, &pose).into_iter().zip(stood);
                    let stays = feet.all(|(now, was)| now.distance(was) < NEAR);
                    assert!(
                        reaction != Reaction::Dodge || stays,
                        "{told}: a foot slides"
                    );
                    was = pose.y;
                }
            }
        }
    }
}
