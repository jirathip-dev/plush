use loom_render::Vec3;
use plush_loom::frame_mat4;
use plush_sewn::toy::{Stride, seated};

use super::idle;
use crate::toys;

#[test]
fn a_foot_on_the_ground_stays_where_it_is() {
    for (name, pattern) in toys::all() {
        let (stride, rig) = (Stride::of(&pattern), pattern.rig.clone());
        let feet = |distance: f32| {
            let pose = stride.pose(&idle(), distance, 1.0);
            let shoes = rig.skeleton(&pose, 0.0, 0.0).shoe;
            shoes.map(|shoe| frame_mat4(&shoe).w_axis.truncate() + Vec3::Z * distance)
        };
        let low = rig.skeleton(&idle(), 0.0, 0.0).shoe;
        let low = low.map(|shoe| shoe.origin[1]);
        let tick = stride.step * 0.01;
        let (mut still, mut both) = (0_u16, 0_u16);
        for i in 0..200_u16 {
            let now = feet(f32::from(i) * tick);
            let next = feet(f32::from(i + 1) * tick);
            let mut down = 0_u16;
            for ((a, b), low) in now.iter().zip(&next).zip(low) {
                let on = a.y < low + 0.002 * stride.step && b.y < low + 0.002 * stride.step;
                if on {
                    down += 1;
                    let slip = a.distance(*b);
                    assert!(
                        slip < tick * 0.35,
                        "{name}: a planted foot slips {slip} at {i}"
                    );
                }
            }
            assert!(down > 0, "{name}: both feet are off the ground at {i}");
            still += down;
            both += u16::from(down == 2);
        }
        assert!(still > 200 && both > 5, "{name}: {still} {both}");
    }
}

#[test]
fn heavy_toys_waddle_and_light_ones_step_higher() {
    let mut walks: Vec<_> = toys::all()
        .into_iter()
        .map(|(_, pattern)| (pattern.weight, Stride::of(&pattern)))
        .collect();
    walks.sort_by(|a, b| a.0.total_cmp(&b.0));
    if let [(_, light), .., (_, heavy)] = walks.as_slice() {
        assert!(heavy.waddle > light.waddle && heavy.swing < light.swing);
        assert!(heavy.crouch / heavy.step > light.crouch / light.step);
        assert!(heavy.lift / heavy.step < light.lift / light.step);
    }
}

#[test]
fn a_seated_toy_rests_on_its_seat_with_its_feet_ahead() {
    for (name, pattern) in toys::all() {
        let shape = pattern.shape();
        for seat in [0.0, 0.4 * shape.rig.hips[1]] {
            let pose = seated(&shape, &idle(), seat);
            let sk = shape.rig.skeleton(&pose, 0.0, 0.0);
            let hips = frame_mat4(&sk.hips);
            let under = hips.transform_point3(shape.torso.at).y - shape.torso.size.y * 0.5;
            assert!(
                (under - seat).abs() < 0.12 * shape.torso.size.y,
                "{name}: {under} on {seat}"
            );
            assert!(
                sk.shoe
                    .iter()
                    .all(|shoe| shoe.origin[2] > sk.hips.origin[2]),
                "{name}"
            );
            assert!(sk.shoe.iter().all(|shoe| shoe.origin[1] > -0.01), "{name}");
        }
    }
}
