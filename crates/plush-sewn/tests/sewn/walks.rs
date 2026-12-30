use plush_loom::frame_mat4;
use plush_sewn::toy::{Stride, seated};

use super::idle;
use crate::toys;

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
