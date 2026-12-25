#![allow(clippy::print_stdout, reason = "the example reports what it baked")]

#[path = "../../tests/sewn/outfits/mod.rs"]
mod outfits;
#[path = "../../tests/sewn/toys/mod.rs"]
mod toys;
mod turns;

use std::fmt::Write;

use plush_sewn::{Outfit, Pattern, Sewn, SewnMesh};

struct Case {
    name: String,
    pattern: Pattern,
    outfit: Outfit,
}

fn cases() -> Vec<Case> {
    let plate = outfits::all()
        .into_iter()
        .filter(|(name, _)| *name == "plate");
    let bare = std::iter::once(("bare", Outfit::default()));
    let wears: Vec<_> = bare.chain(plate).collect();
    let mut cases = Vec::new();
    for (wears, outfit) in wears {
        cases.extend(toys::all().into_iter().map(|(name, pattern)| Case {
            name: format!("{name} {wears}"),
            pattern,
            outfit: outfit.clone(),
        }));
    }
    cases
}

fn report(name: &str, toy: &Sewn) -> Result<String, std::fmt::Error> {
    let mut line = name.to_owned();
    for (side, near) in [("near", true), ("far", false)] {
        let meshes = toy.meshes(near);
        let sum = |count: fn(&SewnMesh) -> usize| meshes.iter().map(count).sum::<usize>();
        let vertices = sum(|mesh| mesh.vertices.len());
        let triangles = sum(SewnMesh::triangles);
        let fibres = sum(|mesh| mesh.coat.as_ref().map_or(0, |(_, roots)| roots.len()));
        write!(
            line,
            ", {side}: {} meshes {vertices} vertices {triangles} triangles {fibres} fibres",
            meshes.len()
        )?;
    }
    Ok(line)
}

#[cfg(not(target_family = "wasm"))]
fn main() -> Result<(), std::fmt::Error> {
    for case in cases() {
        let toy = Sewn::dressed(&case.pattern, &case.outfit);
        println!("{}", report(&case.name, &toy)?);
    }
    Ok(())
}

#[cfg(target_family = "wasm")]
fn main() -> std::process::ExitCode {
    turns::take()
}
