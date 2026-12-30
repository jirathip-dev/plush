use loom_render::Vec3;
use plush_sewn::toy::{Stride, seated};
use plush_sewn::{Fabric, Garment, Outfit, Prop};

use super::solid::Solid;
use super::{idle, plain};
use crate::baked;
use crate::toys;

#[test]
fn a_long_robe_lies_over_the_legs_and_on_the_floor_of_a_seated_toy() {
    let robe = Garment::robe(Fabric::METAL.dyed([0.5; 3]));
    for (name, pattern) in toys::all() {
        let toy = baked::dressed(&pattern, &Outfit::default().with(robe));
        let palette = toy.palette(&seated(&pattern.shape(), &idle(), 0.0), &plain());
        let rest = Solid::of(toy.meshes(true), |fabric| fabric != Fabric::METAL);
        let body = rest.posed(&palette);
        let cloth = Solid::of(toy.meshes(true), |fabric| fabric == Fabric::METAL).posed(&palette);
        let low = cloth.at.iter().fold(f32::MAX, |low, p| low.min(p.y));
        assert!(low > -0.012 * toy.height(), "{name}: cloth {low} deep");
        let feet = rest.at.iter().zip(&body.at);
        let feet = feet.filter(|(was, _)| was.y < 0.10 * toy.height());
        let (mut all, mut bare) = (0_u16, 0_u16);
        for (_, p) in feet.step_by(5) {
            let heights: Vec<f32> = cloth.crossings(*p, Vec3::Y).collect();
            all += 1;
            bare += u16::from(!heights.is_empty() && heights.iter().all(|up| *up < 0.0));
        }
        let share = f32::from(bare) / f32::from(all.max(1));
        assert!(all > 20 && share < 0.10, "{name}: {share} above the robe");
    }
}

#[test]
fn nothing_worn_on_the_head_hides_the_eyes() {
    let metal = Fabric::METAL.dyed([0.5; 3]);
    for (name, pattern) in toys::all() {
        let worn = [
            ("hood", Outfit::default().with(Garment::hood(metal))),
            ("helm", Outfit::default().with(Garment::helm(metal))),
            (
                "hat",
                Outfit::default().bearing(Prop::tall_hat(metal, metal)),
            ),
        ];
        for (wears, outfit) in worn {
            let toy = baked::dressed(&pattern, &outfit);
            let over = Solid::of(toy.meshes(true), |fabric| fabric == Fabric::METAL);
            let eyes = Solid::of(toy.meshes(true), |fabric| fabric == Fabric::GLOSS);
            let front = |p: &&Vec3| p.x.abs() > 0.03 && (p.y - toy.eye_height()).abs() < 0.02;
            let seen: Vec<_> = eyes.at.iter().filter(front).collect();
            assert!(!seen.is_empty(), "{name}");
            let hidden = seen
                .iter()
                .filter(|p| over.crossings(***p, Vec3::Z).any(|on| on > 0.0));
            assert_eq!(hidden.count(), 0, "{name}: the {wears} hides an eye");
        }
    }
}

#[test]
fn a_far_toy_keeps_its_patches_and_its_shield_in_their_own_colours() {
    let (red, white) = ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    let shield = Prop::kite_shield(Fabric::CLOTH.dyed(red), Fabric::CLOTH.dyed(white));
    for (name, pattern) in toys::all() {
        let toy = baked::dressed(&pattern, &Outfit::default().bearing(shield));
        let vertices = || toy.meshes(false).iter().flat_map(|mesh| &mesh.vertices);
        for (part, own) in [("face", [255, 0, 0]), ("cross", [0, 0, 255])] {
            let count = vertices().filter(|v| v.colour.starts_with(&own)).count();
            assert!(count > 20, "{name}: {count} corners of the shield's {part}");
        }
    }
}

#[test]
fn a_far_pose_moves_a_dressed_toy_as_the_near_one_does() {
    let robe = Garment::robe(Fabric::METAL.dyed([0.5; 3]));
    for (name, pattern) in toys::all() {
        let toy = baked::dressed(&pattern, &Outfit::default().with(robe));
        let own = Solid::of(toy.meshes(false), |_| true);
        let stride = Stride::of(&pattern);
        for pose in [idle(), stride.pose(&idle(), stride.step * 0.7, 1.0)] {
            let near = toy.palette(&pose, &plain());
            let far = toy.far_palette(&pose, &plain());
            assert_eq!(near.len(), far.len(), "{name}");
            let (near, far) = (own.posed(&near), own.posed(&far));
            let pairs = near.at.iter().zip(&far.at);
            let off = pairs.fold(0.0_f32, |most, (a, b)| most.max(a.distance(*b)));
            assert!(off < 0.13 * toy.height(), "{name}: {off} apart");
        }
    }
}
