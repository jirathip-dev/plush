use loom_render::Vec3;
use proptest::prelude::*;
use proptest::sample::select;

use crate::gesture::tests::any::{config, pose, species};
use crate::{BodyShape, Gear, Layer, Loadout, Look, PartSlot};

fn grown(mut shape: BodyShape, by: f32) -> BodyShape {
    shape.head.skull *= by;
    shape.arm.size *= by;
    shape.torso.size *= by;
    for own in [&mut shape.belly, &mut shape.torso] {
        own.at *= by;
    }
    shape.belly.size *= by;
    shape
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn gear_is_whole_grows_with_its_wearer_and_leaves_the_eyes_free(
        own in species(),
        pose in pose(),
        gear in select(vec![
            Gear::Cap, Gear::Helm, Gear::Vest, Gear::Pauldrons, Gear::Cloak, Gear::Pack, Gear::Belt,
        ]),
        by in 1.05_f32..2.0,
    ) {
        let shape = own.shape();
        let (small, large) = (gear.pieces(&shape), gear.pieces(&grown(shape.clone(), by)));
        prop_assert!(small.len() >= 2 && small.len() == large.len());
        for ((_, small, _), (_, large, _)) in small.iter().zip(&large) {
            prop_assert!(small.size.min_element() > 0.0 && large.size.cmpge(small.size).all());
        }
        let main = small.iter().zip(&large).map(|(small, large)| large.1.size / small.1.size);
        prop_assert!(main.take(1).all(|grew| grew.distance(Vec3::splat(by)) < 1e-4));
        let held = [Gear::Shield, Gear::Staff].map(|gear| gear.pieces(&shape)).concat();
        prop_assert!(held.len() == 4 && held.iter().all(|own| own.1.size.min_element() > 0.0));
        let mut loadout = Loadout::default();
        loadout.wear(Layer::Head, if gear == Gear::Cap { gear } else { Gear::Helm });
        let worn = loadout.parts(&shape, &pose);
        let drawn = shape.articulate(&pose, &Look::default()).parts;
        for eye in drawn.iter().filter(|part| part.slot == PartSlot::Eye) {
            let front = eye.local.transform_point3(Vec3::Z * eye.size.z * 0.5);
            for worn in &worn {
                let at = worn.local.inverse().transform_point3(front) * 2.0 / worn.size;
                prop_assert!(at.length() > 1.0, "{own:?} wears it over an eye");
            }
        }
    }
}
