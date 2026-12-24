use super::spec_root;
use plushspec::{Plush, PlushOutfit, PlushSpecError, SceneSpec, convert};
use serde_json::{Value, json};
use std::error::Error;
use std::fs;
use std::process::Command;

fn tree(path: &str) -> Result<Value, Box<dyn Error>> {
    let raw = fs::read_to_string(spec_root().join("fixtures").join(path))?;
    Ok(serde_json::from_str(&raw)?)
}

fn holder<'a>(
    tree: &'a mut Value,
    at: &str,
) -> Result<&'a mut serde_json::Map<String, Value>, String> {
    let found = tree.pointer_mut(at).and_then(Value::as_object_mut);
    found.ok_or(at.to_string())
}

#[test]
fn a_version_1_scene_gets_its_backdrops_lamp_and_prop() -> Result<(), Box<dyn Error>> {
    let lamps = tree("v1/backdrop-lamps.json")?;
    for (name, lamp) in lamps.as_object().ok_or("lamps")? {
        if name == "description" {
            continue;
        }
        let mut old = tree("v1/neutral-scene.scene.json")?;
        holder(&mut old, "")?.insert("backdrop".into(), name.as_str().into());
        let scene = SceneSpec::from_json_str(&old.to_string())?;
        let placed: Vec<&str> = scene.props.iter().map(|p| p.prop.as_str()).collect();
        assert_eq!(placed, [name]);
        let got = json!({ "accent_pos": scene.lighting.accent_pos, "accent_power": scene.lighting.accent_power });
        for key in ["accent_pos", "accent_power"] {
            let read = |v: &Value| v.get(key).cloned().map(serde_json::from_value::<[f32; 3]>);
            assert_eq!(read(&got).transpose()?, read(lamp).transpose()?, "{name}");
        }
    }
    Ok(())
}

#[test]
fn what_a_version_2_file_already_writes_is_kept() -> Result<(), Box<dyn Error>> {
    let mut old = tree("v2/neutral-plush.plush.json")?;
    let accent = json!([0.9, 0.1, 0.2]);
    holder(&mut old, "/palette")?.insert("shoe_accent".into(), accent);
    holder(&mut old, "/gait")?.insert("pace".into(), json!(0.8));
    let plush = Plush::read(&old.to_string())?;
    assert_eq!(plush.spec().palette.shoe_accent, [0.9, 0.1, 0.2]);
    assert!((plush.spec().gait.pace - 0.8).abs() < f32::EPSILON);
    let mut colourless = tree("v2/neutral-plush.plush.json")?;
    holder(&mut colourless, "/palette")?.remove("shoe_upper");
    let refused = Plush::read(&colourless.to_string());
    assert!(
        matches!(&refused, Err(PlushSpecError::LookNotWritten { what }) if what == "palette: `shoe_accent`"),
        "{refused:?}"
    );
    Ok(())
}

#[test]
fn an_unknown_key_is_named_however_deep() -> Result<(), Box<dyn Error>> {
    for (at, want) in [
        ("", "/extra"),
        ("/body/parts/1", "/body/parts/1/extra"),
        ("/body/paint/skin/rules/2", "/body/paint/skin/rules/2/extra"),
    ] {
        let mut plush = tree("neutral-plush.plush.json")?;
        holder(&mut plush, at)?.insert("extra".into(), json!(1));
        let got = convert::plush(&plush.to_string()).map_err(|e| e.to_string());
        let said = format!("a key the schema does not know: `{want}`");
        assert_eq!(got.err(), Some(said));
    }
    Ok(())
}

#[test]
fn an_outfit_layers_new_rules_lets_and_base_fields() -> Result<(), Box<dyn Error>> {
    let plush = Plush::read(&tree("neutral-plush.plush.json")?.to_string())?;
    let mut outfit = tree("neutral-outfit.outfit.json")?;
    let glow = json!([{ "when": "p.x > 9.0", "set": { "spec": "0.1" } }, { "name": "glow", "set": { "spec": "0.2" } }]);
    let paint = json!({ "base": { "spec": "0.75" }, "let": [["shine", "1.0"]], "rules": glow });
    holder(&mut outfit, "/body/paint")?.insert("skin".into(), paint);
    holder(&mut outfit, "/palette")?.insert("shoe_sole".into(), json!([0.1, 0.2, 0.3]));
    let worn = plush.wearing(&PlushOutfit::from_json_str(&outfit.to_string())?)?;
    let skin = |p: &Plush| p.spec().body.paint.get("skin").cloned().ok_or("skin");
    let (before, after) = (skin(&plush)?, skin(&worn)?);
    assert_eq!(after.base.get("spec").map(String::as_str), Some("0.75"));
    assert_eq!(after.base.get("sheen"), before.base.get("sheen"));
    assert_eq!(after.lets.len(), before.lets.len() + 1);
    let kept = after.rules.get(..before.rules.len());
    assert_eq!(kept, Some(before.rules.as_slice()));
    assert_eq!(after.rules.len(), before.rules.len() + 2);
    assert_eq!(worn.spec().palette.shoe_sole, [0.1, 0.2, 0.3]);
    Ok(())
}

#[test]
fn a_written_surface_keeps_its_fields_in_order() -> Result<(), Box<dyn Error>> {
    let json = convert::plush(&tree("neutral-plush.plush.json")?.to_string())?.json;
    let base = json.split("\"base\": {").nth(1).ok_or("base")?;
    let keys = ["alb", "spec", "gloss", "wrap", "sheen", "emit"];
    let at: Vec<Option<usize>> = keys.map(|k| base.find(&format!("\"{k}\""))).to_vec();
    assert!(at.iter().all(Option::is_some) && at.is_sorted(), "{at:?}");
    Ok(())
}

#[test]
fn the_command_says_how_it_is_used_and_names_a_file_it_cannot_take() -> Result<(), Box<dyn Error>> {
    let run = |args: &[&str]| -> Result<(Option<i32>, String), Box<dyn Error>> {
        let out = Command::new(env!("CARGO_BIN_EXE_plush-convert"));
        let out = { out }.args(args).output()?;
        Ok((out.status.code(), String::from_utf8(out.stderr)?))
    };
    for args in [&[][..], &["--check"], &["--fix", "a.plush.json"]] {
        let (code, said) = run(args)?;
        assert_eq!(code, Some(2), "{args:?}");
        assert!(
            said.starts_with("usage: plush-convert [--check] FILE"),
            "{said}"
        );
    }
    let (code, said) = run(&["notes.txt"])?;
    assert_eq!(code, Some(1));
    let want = "notes.txt: not a .plush.json, .outfit.json, .scene.json or .prop.json file\n";
    assert_eq!(said, want);
    Ok(())
}
