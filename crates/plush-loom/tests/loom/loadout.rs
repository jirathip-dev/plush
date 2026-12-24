use loom_render::{Mat4, Vec3};
use plush_loom::{
    Activity, Expression, Gear, Gesture, Layer, Loadout, Look, PartSlot, Reaction, Sockets,
    Species, activity_pose,
};

const KIT: [(Layer, Gear); 7] = [
    (Layer::Head, Gear::Helm),
    (Layer::Chest, Gear::Vest),
    (Layer::Shoulders, Gear::Pauldrons),
    (Layer::Back, Gear::Cloak),
    (Layer::Belt, Gear::Belt),
    (Layer::HandLeft, Gear::Shield),
    (Layer::HandRight, Gear::Staff),
];

fn kitted() -> Loadout {
    let mut loadout = Loadout::default();
    for (layer, gear) in KIT {
        loadout.wear(layer, gear);
    }
    loadout
}

#[test]
fn layers_show_hide_and_come_off_one_by_one() {
    let (shape, mut loadout) = (Species::Standard.shape(), kitted());
    let pose = activity_pose(Activity::Idle, Expression::Neutral, 0.0);
    let count = |loadout: &Loadout, layer| {
        let parts = loadout.parts(&shape, &pose);
        parts.iter().filter(|part| part.layer == layer).count()
    };
    for (layer, gear) in KIT {
        assert_eq!(loadout.visible(layer), Some(gear));
        let (all, own) = (loadout.parts(&shape, &pose).len(), count(&loadout, layer));
        assert!(own > 0);
        loadout.show(layer, false);
        assert_eq!((loadout.visible(layer), count(&loadout, layer)), (None, 0));
        assert_eq!(loadout.parts(&shape, &pose).len(), all - own);
        loadout.show(layer, true);
        assert_eq!(count(&loadout, layer), own);
        assert_eq!(loadout.remove(layer), Some(gear));
        loadout.show(layer, true);
        assert_eq!(
            (loadout.visible(layer), loadout.remove(layer)),
            (None, None)
        );
    }
    loadout.wear(Layer::Back, Gear::Host);
    assert_eq!(loadout.visible(Layer::Back), Some(Gear::Host));
    assert_eq!(loadout.parts(&shape, &pose), []);
}

#[test]
fn sockets_match_the_frame_and_follow_the_pose() {
    for species in Species::ALL {
        let shape = species.shape();
        let base = activity_pose(Activity::Idle, Expression::Neutral, 0.0);
        let rest = Sockets::of(&shape, &base);
        let frame = shape.articulate(&base, &Look::default());
        assert_eq!(rest.at(Layer::HandRight), [frame.tool_socket]);
        assert_eq!(rest.at(Layer::Head), [frame.hat_socket]);
        assert!(rest.chest.w_axis.z > 0.1 && rest.back.w_axis.z < -0.1);
        assert!(rest.belt.w_axis.y < rest.chest.w_axis.y);
        assert!(rest.shoulders[0].w_axis.x < 0.0 && rest.shoulders[1].w_axis.x > 0.0);
        let down = Reaction::Defeat.sample(&shape, &base, 1.0);
        let slumped = Sockets::of(&shape, &down);
        for layer in Layer::ALL {
            for (a, b) in rest.at(layer).iter().zip(slumped.at(layer)) {
                assert!(
                    b.is_finite() && a.w_axis.distance(b.w_axis) > 0.1,
                    "{layer:?}"
                );
            }
        }
    }
}

#[test]
fn gear_keeps_its_place_on_the_body_and_fits_every_species() {
    let loadout = kitted();
    for species in Species::ALL {
        let shape = species.shape();
        let base = activity_pose(Activity::Idle, Expression::Neutral, 0.0);
        let pose = Gesture::Recoil.sample(&base, 0.18);
        let local = |pose| {
            let frame = shape.articulate(pose, &Look::default());
            let hips = frame.parts.first().map_or(Mat4::NAN, |torso| torso.local);
            let parts = loadout.parts(&shape, pose);
            let vest = parts.iter().find(|part| part.layer == Layer::Chest);
            vest.map_or(Mat4::NAN, |vest| hips.inverse() * vest.local)
        };
        assert!(local(&base).abs_diff_eq(local(&pose), 1e-4), "{species:?}");
        let frame = shape.articulate(&pose, &Look::default());
        let parts = loadout.parts(&shape, &pose);
        assert!(
            parts
                .iter()
                .all(|part| part.local.is_finite() && part.size.min_element() > 0.0)
        );
        let eyes = frame.parts.iter().filter(|part| part.slot == PartSlot::Eye);
        for eye in eyes {
            let front = eye.local.transform_point3(Vec3::Z * eye.size.z * 0.5);
            for worn in parts.iter().filter(|part| part.layer == Layer::Head) {
                let at = worn.local.inverse().transform_point3(front) * 2.0 / worn.size;
                assert!(at.length() > 1.0, "{species:?} helm covers an eye");
            }
        }
    }
}
