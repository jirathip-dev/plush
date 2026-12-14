use std::sync::OnceLock;

use loom_render::{Device, Stylised};
use plush_loom::{Bake, PlushMesh, bake, material};

use crate::{Result, dressed, plush, pose};

fn coarse() -> Bake {
    Bake {
        cell: 0.1,
        ..Bake::default()
    }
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

fn stand() -> &'static [Vec<PlushMesh>] {
    static STAND: OnceLock<Vec<Vec<PlushMesh>>> = OnceLock::new();
    STAND.get_or_init(|| {
        let baked = || {
            Ok::<_, Box<dyn std::error::Error>>(bake(
                &plush()?,
                &[pose("stand")?, pose("wave")?],
                &coarse(),
            )?)
        };
        baked().unwrap_or_default()
    })
}

#[test]
fn each_pose_asked_gets_its_own_meshes_from_loom() -> Result {
    let [stand, wave] = stand() else {
        return Err("not one list a pose".into());
    };
    for meshes in [stand, wave] {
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
    }
    assert_ne!(bits(stand), bits(wave));
    Ok(())
}

#[test]
fn baking_twice_gives_identical_bytes() -> Result {
    let again = bake(&plush()?, &[pose("stand")?, pose("wave")?], &coarse())?;
    let first: Vec<_> = stand().iter().map(|m| bits(m)).collect();
    let second: Vec<_> = again.iter().map(|m| bits(m)).collect();
    assert!(!first.iter().any(Vec::is_empty));
    assert_eq!(first, second);
    Ok(())
}

#[test]
fn crevice_ao_darkens_the_vertex_colours() -> Result {
    let open = Bake {
        crevice: 0.0,
        ..coarse()
    };
    let flat = bake(&plush()?, &[pose("stand")?], &open)?;
    let shaded = stand().first().ok_or("no stand")?;
    let (mut darker, mut total) = (0, 0);
    for (lit, unlit) in shaded.iter().zip(flat.first().ok_or("no flat")?) {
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
    let mut props = coarse();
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
