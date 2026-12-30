use plush_sewn::{Fabric, Outfit, Prop};

use super::solid::Solid;
use crate::baked;
use crate::toys;

#[test]
fn a_tall_hat_has_no_triangle_turned_against_its_neighbours() {
    let metal = Fabric::METAL.dyed([0.5; 3]);
    let outfit = Outfit::default().bearing(Prop::tall_hat(metal, metal));
    for (name, pattern) in toys::all() {
        let toy = baked::dressed(&pattern, &outfit);
        for near in [true, false] {
            let hat = Solid::of(toy.meshes(near), |fabric| fabric == Fabric::METAL);
            assert!(hat.tris.len() > 100, "{name} near={near}");
            assert_eq!(hat.torn_edges(), 0, "{name} near={near}");
        }
    }
}
