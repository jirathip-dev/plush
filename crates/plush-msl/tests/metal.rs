use plush_msl::metal;
use plushspec::{Plush, PlushOutfit, Prop, SceneSpec};
use std::error::Error;
use std::fs;
use std::path::PathBuf;

type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

const CALLER: &str = "
kernel void plush_probe(
    constant PlushRig& rig [[buffer(0)]],
    constant PlushProps& props [[buffer(1)]],
    device float* out [[buffer(2)]],
    uint i [[thread_position_in_grid]]
) {
    metal::float3 p = metal::float3(float(i) * 0.01, 0.5, 0.0);
    PlushHit body = plush_distance(p, rig);
    PlushHit coarse = plush_coarse(p, rig);
    PlushHit skin = plush_skin(p, rig);
    PlushHit room = plush_props_distance(p, props);
    float gloss = plush_surface(p, body.part, rig).gloss + plush_props_surface(p, room.part, props).gloss;
    out[i] = body.distance + coarse.distance + skin.fur + room.distance + gloss;
}
";

fn fixture(name: &str) -> Result<String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../spec/fixtures");
    Ok(fs::read_to_string(root.join(name))?)
}

fn fixture_texts() -> Result<Vec<(String, String)>> {
    let bare = Plush::read(&fixture("neutral-plush.plush.json")?)?;
    let dressed = bare.wearing(&PlushOutfit::from_json_str(&fixture(
        "neutral-outfit.outfit.json",
    )?)?)?;
    let props = [
        Prop::read(&fixture("studio.prop.json")?)?,
        Prop::read(&fixture("neutral-block.prop.json")?)?,
    ];
    let props: Vec<&Prop> = props.iter().collect();
    let mut texts = Vec::new();
    for (name, plush) in [("bare", &bare), ("dressed", &dressed)] {
        for scene in ["neutral-scene.scene.json", "neutral-yard.scene.json"] {
            let room =
                plush_wgsl::props_shader(&SceneSpec::from_json_str(&fixture(scene)?)?, &props)?;
            let wgsl = plush_wgsl::shader(plush).wgsl + &room.wgsl;
            texts.push((format!("{name} in {scene}"), metal(&wgsl)?));
        }
    }
    Ok(texts)
}

#[test]
fn each_fixture_comes_out_with_the_names_a_caller_uses() -> Result {
    for (what, msl) in fixture_texts()? {
        for name in [
            "struct PlushRig {",
            "struct PlushProps {",
            "PlushHit plush_distance(",
            "PlushHit plush_coarse(",
            "PlushHit plush_skin(",
            "PlushSurface plush_surface(",
            "PlushHit plush_props_distance(",
            "PlushSurface plush_props_surface(",
        ] {
            assert!(msl.contains(name), "{what}: {name}");
        }
    }
    Ok(())
}

#[test]
fn text_that_is_not_valid_wgsl_is_refused_with_nagas_message() {
    let refused = metal("fn plush_distance(p: vec3<f32>) -> f32 { return q; }");
    let why = refused.err().map(|e| e.why).unwrap_or_default();
    assert!(
        why.contains("no definition in scope for identifier: `q`"),
        "{why}"
    );
}

#[cfg(target_os = "macos")]
#[test]
fn the_metal_compiler_compiles_each_fixture_with_a_caller() -> Result {
    use std::process::Command;
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("plush-msl");
    fs::create_dir_all(&dir)?;
    for (i, (what, msl)) in fixture_texts()?.into_iter().enumerate() {
        let source = dir.join(format!("fixture-{i}.metal"));
        fs::write(&source, msl + CALLER)?;
        let out = Command::new("xcrun")
            .args(["-sdk", "macosx", "metal", "-c"])
            .arg(&source)
            .arg("-o")
            .arg(dir.join(format!("fixture-{i}.air")))
            .output()?;
        let said = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{what}: {said}");
    }
    Ok(())
}
