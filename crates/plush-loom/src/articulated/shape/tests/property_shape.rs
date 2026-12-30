use loom_render::{Mat4, Vec3};
use proptest::prelude::*;

use crate::gesture::tests::any::{config, pose};
use crate::{ArticulatedFrame, Face, Idle, Look, PartSlot, Quadruped, Sides, Species};

fn gaps(frame: &ArticulatedFrame) -> Vec<f32> {
    let of = |slot| frame.parts.iter().filter(move |part| part.slot == slot);
    let mut skull = of(PartSlot::Head).map(|part| part.local * Mat4::from_scale(part.size * 0.5));
    let skull = skull.next().unwrap_or(Mat4::NAN).inverse();
    let brows = of(PartSlot::Brow).map(|brow| {
        let on = |i: u8| f32::from(i) / 8.0 - 0.5;
        let back = (0..=8).flat_map(|i| (0..=8).map(move |j| Vec3::new(on(i), on(j), -0.5)));
        let deep = back.map(|at| {
            let p = brow.local.transform_point3(at * brow.size);
            skull.transform_point3(p).length() - 1.0
        });
        deep.fold(f32::MAX, f32::min)
    });
    brows.collect()
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_brow_stays_on_every_skull_however_raise_and_knit_are_set(
        pose in pose(),
        [left, right, knit_l, knit_r] in prop::array::uniform4(prop_oneof![
            -1.0_f32..1.0,
            prop::sample::select(vec![-1.0_f32, 1.0]),
        ]),
    ) {
        let raise = Sides { left, right };
        let knit = Sides { left: knit_l, right: knit_r };
        let look = Look { face: Face { raise, knit, ..Face::default() }, ..Look::default() };
        let mut shapes = Species::ALL.map(Species::shape).to_vec();
        for at in [Vec3::new(0.18, 0.24, 0.31), Vec3::new(0.1, 0.32, 0.25)] {
            let mut shape = Species::Standard.shape();
            shape.head.brow.at = at;
            shapes.push(shape);
        }
        let four = Quadruped::default();
        let four = four.articulate(&four.standing(Idle::default()), &look);
        let frames = shapes.iter().map(|shape| shape.articulate(&pose, &look));
        for frame in frames.chain([four]) {
            let gaps = gaps(&frame);
            prop_assert!(gaps.len() == 2 && gaps.iter().all(|gap| (-0.12..0.0).contains(gap)), "{gaps:?}");
        }
    }
}
