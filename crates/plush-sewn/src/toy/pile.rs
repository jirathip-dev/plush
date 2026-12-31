use loom_render::Coat;

use super::side::Level;
use crate::needle::goods::SewnMesh;

pub(super) fn standing(level: &Level, unit: f32) -> Option<(Coat, Vec<f32>)> {
    let tall = |mesh: &SewnMesh| {
        let grown = mesh.coat.as_ref().filter(|(_, roots)| !roots.is_empty());
        grown.map_or(0.0, |(coat, _)| coat.tall())
    };
    let Level { meshes, hard, .. } = level;
    let coats = meshes.iter().filter(|mesh| tall(mesh) > 0.0);
    let longest = coats.max_by(|a, b| tall(a).total_cmp(&tall(b)))?;
    let (coat, _) = longest.coat.as_ref()?;
    let grown = meshes.iter().flat_map(|mesh| {
        let share = tall(mesh) / tall(longest);
        let own = mesh.coat.as_ref().map(|(coat, _)| {
            let pelt = mesh.pelt(hard, unit);
            pelt.lengths(mesh.fabric, coat)
        });
        let own = own.unwrap_or_else(|| mesh.fur.clone());
        own.into_iter().map(move |fur| fur * share)
    });
    Some((*coat, grown.collect()))
}
