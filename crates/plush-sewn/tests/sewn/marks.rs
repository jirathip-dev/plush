use loom_render::Vec3;
use plush_sewn::pattern::{Area, Bone, Edge, Patch};
use plush_sewn::{Fabric, Garment, Outfit};

use super::solid::Solid;
use crate::baked;
use crate::toys;

#[test]
fn a_toy_is_as_tall_as_its_highest_point() {
    for (name, pattern) in toys::all() {
        let toy = baked::bare(&pattern);
        let (_, high) = Solid::of(toy.meshes(true), |_| true).box_of();
        let over = toy.height() / high.y;
        assert!((over - 1.0).abs() < 0.01, "{name}: {over} of its height");
        let hooded = Outfit::default().with(Garment::hood(Fabric::FELT.dyed([0.5; 3])));
        let dressed = baked::dressed(&pattern, &hooded).height();
        assert!((dressed - toy.height()).abs() < 1e-6, "{name}");
    }
}

#[test]
fn a_patch_right_of_the_middle_has_a_twin_and_one_left_of_it_has_none() {
    for (name, pattern) in toys::all() {
        for (aside, both) in [(0.2, true), (-0.2, false)] {
            let wide = pattern.shape().head.skull;
            let patch = Patch {
                area: Area::Blob {
                    bone: Bone::Head,
                    at: Vec3::new(aside * wide.x, 0.0, wide.z * 0.4),
                    size: wide * Vec3::new(0.3, 0.3, 0.8),
                },
                stuff: Fabric::METAL.dyed([0.5; 3]),
                edge: Edge::Cut,
            };
            let toy = baked::bare(&pattern.clone().patched([patch]));
            let own = Solid::of(toy.meshes(true), |fabric| fabric == Fabric::METAL);
            let on = |side: f32| own.at.iter().filter(|p| p.x * side > 0.01).count();
            assert!(on(-1.0) > 20, "{name} {aside}: {} on the left", on(-1.0));
            assert_eq!(
                on(1.0) > 20,
                both,
                "{name} {aside}: {} on the right",
                on(1.0)
            );
            assert!(both || on(1.0) == 0, "{name}: {} on the right", on(1.0));
        }
    }
}
