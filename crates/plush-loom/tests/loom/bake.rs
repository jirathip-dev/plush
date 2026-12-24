use std::sync::LazyLock;

use loom_render::{Device, Stylised};
use plush_loom::{Bake, PlushMesh, bake, material};

use crate::{Result, dressed, plush, pose};

fn at_cell(cell: f32) -> Bake {
    Bake {
        cell,
        ..Bake::default()
    }
}

fn coarse() -> Bake {
    at_cell(0.25)
}

fn bits(meshes: &[PlushMesh]) -> Vec<u32> {
    meshes
        .iter()
        .flat_map(|m| {
            let mesh = &m.mesh;
            let at = mesh
                .at
                .iter()
                .chain(&mesh.normal)
                .flat_map(loom_render::Vec3::to_array);
            let uv = mesh.uv.iter().flat_map(|v| [v.x, v.y]);
            let colour = mesh.colour.iter().map(|c| u32::from_le_bytes(*c));
            at.chain(uv)
                .map(f32::to_bits)
                .chain(colour)
                .chain(mesh.index.iter().copied())
        })
        .collect()
}

fn baked(name: &str, settings: &Bake) -> Result<Vec<PlushMesh>> {
    let mut poses = bake(&plush()?, &[pose(name)?], settings)?;
    Ok(poses.pop().ok_or("no list for the pose")?)
}

fn stand() -> Result<&'static [PlushMesh]> {
    static STAND: LazyLock<std::result::Result<Vec<PlushMesh>, String>> =
        LazyLock::new(|| baked("stand", &coarse()).map_err(|why| why.to_string()));
    STAND.as_deref().map_err(|why| why.as_str().into())
}

fn bakes_a_dense_skin(name: &str) -> Result {
    let meshes = baked(name, &at_cell(0.12))?;
    let skin = meshes
        .iter()
        .find(|m| m.material == "skin")
        .ok_or("no skin")?;
    assert!(
        skin.mesh.index.len() >= 3 * 500,
        "{}",
        skin.mesh.index.len()
    );
    assert_eq!(skin.mesh.index.len() % 3, 0);
    assert_eq!(skin.mesh.at.len(), skin.mesh.colour.len());
    Ok(())
}

#[test]
fn a_standing_plush_bakes_to_a_dense_skin() -> Result {
    bakes_a_dense_skin("stand")
}

#[test]
fn a_waving_plush_bakes_to_a_dense_skin() -> Result {
    bakes_a_dense_skin("wave")
}

#[test]
fn each_pose_asked_gets_its_own_meshes_and_baking_twice_gives_identical_bytes() -> Result {
    let asked = [pose("stand")?, pose("wave")?];
    let again = bake(&plush()?, &asked, &coarse())?;
    let again: Vec<_> = again.iter().map(|m| bits(m)).collect();
    let first = [bits(stand()?), bits(&baked("wave", &coarse())?)];
    assert!(!first.iter().any(Vec::is_empty));
    assert_ne!(first[0], first[1]);
    assert_eq!(again, first);
    Ok(())
}

#[test]
fn crevice_ao_darkens_the_vertex_colours() -> Result {
    let open = Bake {
        crevice: 0.0,
        ..coarse()
    };
    let (shaded, flat) = (stand()?, baked("stand", &open)?);
    assert_eq!(shaded.len(), flat.len());
    let (mut darker, mut total) = (0, 0);
    for (lit, unlit) in shaded.iter().zip(&flat) {
        assert_eq!(lit.mesh.at, unlit.mesh.at, "{}", lit.material);
        for (ao, none) in lit.mesh.colour.iter().zip(&unlit.mesh.colour) {
            assert!(
                ao.iter().zip(none).take(3).all(|(a, n)| a <= n),
                "{ao:?} over {none:?}"
            );
            assert_eq!(ao[3], none[3]);
            darker += usize::from(ao.iter().zip(none).take(3).any(|(a, n)| a < n));
            total += 1;
        }
    }
    assert!(darker * 20 > total, "{darker} of {total} vertices darkened");
    Ok(())
}

#[test]
fn fleece_gets_the_plush_terms_and_hard_materials_plain_pbr() -> Result {
    let mut device = Device::recording((1, 1))?;
    let fibre = device.texture(&[255; 4], (1, 1));
    let mut props = at_cell(0.4);
    for small in ["boot", "crate"] {
        props.fine.insert(small.to_owned(), 0.15);
    }
    props.channels.floats.insert("props".to_owned(), 1.0);
    let baked = bake(&dressed()?, &[pose("stand")?], &props)?;
    let meshes = baked.first().ok_or("no stand")?;
    let look = |name: &str| {
        let mesh = meshes
            .iter()
            .find(|m| m.material == name)
            .ok_or(format!("no {name}"))?;
        Ok::<_, String>(material(&mesh.surface, fibre))
    };
    let skin = look("skin")?.stylised;
    assert!((skin.wrap.ok_or("no wrap")? - 0.4).abs() < 1e-3, "{skin:?}");
    assert!(skin.hemisphere.is_some() && skin.rim.is_some() && skin.triplanar.is_some());
    for hard in ["boot", "crate"] {
        let m = look(hard)?;
        assert_eq!(m.stylised, Stylised::default(), "{hard}");
        assert_eq!(m.sheen, [0.0; 3], "{hard}");
    }
    Ok(())
}
