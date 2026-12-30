use std::collections::BTreeMap;

use loom_render::Mat4;
use proptest::prelude::*;
use proptest::sample::select;

use crate::gesture::tests::any::{config, pose, species};
use crate::{Gear, Layer, Loadout, Look, PartSlot, Sockets};

const GEAR: [Gear; 5] = [
    Gear::Helm,
    Gear::Vest,
    Gear::Cloak,
    Gear::Shield,
    Gear::Host,
];

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_figure_wears_what_was_put_on_last_and_shows_no_more(
        own in species(),
        pose in pose(),
        changes in prop::collection::vec(
            (select(&Layer::ALL[..]), 0..3, select(GEAR.to_vec()), any::<bool>()),
            0..24,
        ),
    ) {
        let (shape, mut loadout, mut worn) = (own.shape(), Loadout::default(), BTreeMap::new());
        for (layer, change, gear, shown) in changes {
            if change == 0 {
                loadout.wear(layer, gear);
                worn.insert(layer, (gear, true));
            } else if change == 1 {
                loadout.show(layer, shown);
                worn.entry(layer).and_modify(|own| own.1 = shown);
            } else {
                prop_assert_eq!(loadout.remove(layer), worn.remove(&layer).map(|(gear, _)| gear));
            }
        }
        let parts = loadout.parts(&shape, &pose);
        for layer in Layer::ALL {
            let shown = worn.get(&layer).filter(|own| own.1).map(|own| own.0);
            prop_assert_eq!(loadout.visible(layer), shown);
            let sockets = if layer == Layer::Shoulders { 2 } else { 1 };
            let count = shown.map_or(0, |gear| sockets * gear.pieces(&shape).len());
            prop_assert_eq!(parts.iter().filter(|part| part.layer == layer).count(), count);
        }
    }

    #[test]
    fn sockets_ride_the_body_of_any_pose(own in species(), poses in prop::array::uniform2(pose())) {
        let shape = own.shape();
        let ridden = poses.map(|pose| {
            let frame = shape.articulate(&pose, &Look::default());
            let own = Sockets::of(&shape, &pose);
            let ([left, right], [one, other]) = (own.shoulders, own.hands);
            let on = [
                (PartSlot::Torso, own.chest, frame.carry_socket),
                (PartSlot::Torso, own.back, own.belt),
                (PartSlot::Head, own.head, frame.hat_socket),
                (PartSlot::Arm, left, right),
                (PartSlot::Paw, one, other),
            ];
            on.map(|(slot, first, last)| {
                let parts = frame.parts.iter().filter(|part| part.slot == slot);
                let bones: Vec<_> = parts.map(|part| part.local.inverse()).collect();
                let bone = |own: Option<&Mat4>| own.copied().unwrap_or(Mat4::NAN);
                [bone(bones.first()) * first, bone(bones.last()) * last]
            })
        });
        let [was, now] = ridden.map(|on| on.as_flattened().to_vec());
        prop_assert!(was.iter().zip(&now).all(|(was, now)| was.abs_diff_eq(*now, 1e-4)));
        let [[chest, carry], [back, belt], ..] = ridden[0].map(|on| on.map(|on| on.w_axis));
        prop_assert!(carry.z > 0.3 && chest.z > 0.1 && back.z < -0.1 && belt.y < chest.y);
    }
}
