use super::spec_root;
use plushspec::convert::{self, Converted, OLDEST_CONVERTED, OLDEST_SCENE_CONVERTED};
use plushspec::{
    Plush, PlushOutfit, PlushSpecError, SCENE_SCHEMA_VERSION, SUPPORTED_SCHEMA_VERSION,
};
use serde_json::Value;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

type Convert = fn(&str) -> Result<Converted, PlushSpecError>;

const KINDS: [(&str, Convert); 2] = [
    ("neutral-plush.plush.json", convert::plush),
    ("neutral-outfit.outfit.json", convert::outfit),
];
const SCENE: &str = "neutral-scene.scene.json";

fn raw(path: &str) -> Result<String, Box<dyn Error>> {
    Ok(fs::read_to_string(spec_root().join("fixtures").join(path))?)
}

fn without(path: &str, at: &str, key: &str) -> Result<String, Box<dyn Error>> {
    let mut tree: Value = serde_json::from_str(&raw(path)?)?;
    let holder = tree.pointer_mut(at).and_then(Value::as_object_mut);
    holder.ok_or(at)?.remove(key).ok_or(key)?;
    Ok(tree.to_string())
}

fn version(path: &str, v: i64) -> Result<String, Box<dyn Error>> {
    let mut tree: Value = serde_json::from_str(&raw(path)?)?;
    *tree.get_mut("schema_version").ok_or(path)? = v.into();
    Ok(tree.to_string())
}

fn not_written<T>(got: Result<T, PlushSpecError>, want: &str) {
    let what = match got {
        Err(PlushSpecError::LookNotWritten { what }) => what,
        Err(other) => other.to_string(),
        Ok(_) => "read".into(),
    };
    assert_eq!(what, want);
}

#[test]
fn version_2_fixtures_convert_to_the_version_3_ones() -> Result<(), Box<dyn Error>> {
    for (name, step) in KINDS {
        let once = step(&raw(&format!("v2/{name}"))?)?;
        assert_eq!(once.from, 2, "{name}");
        let want: Value = serde_json::from_str(&raw(name)?)?;
        assert_eq!(serde_json::from_str::<Value>(&once.json)?, want, "{name}");
        let twice = step(&once.json)?;
        assert_eq!(
            twice,
            Converted {
                json: once.json,
                from: SUPPORTED_SCHEMA_VERSION
            }
        );
    }
    Ok(())
}

fn folder(v: u32, current: u32) -> String {
    if v == current {
        String::new()
    } else {
        format!("v{v}/")
    }
}

#[test]
fn every_converted_version_has_its_fixtures_and_step() -> Result<(), Box<dyn Error>> {
    for v in OLDEST_CONVERTED..=SUPPORTED_SCHEMA_VERSION {
        let folder = folder(v, SUPPORTED_SCHEMA_VERSION);
        for (name, step) in KINDS {
            assert_eq!(
                step(&raw(&format!("{folder}{name}"))?)?.from,
                v,
                "{folder}{name}"
            );
        }
    }
    for v in OLDEST_SCENE_CONVERTED..=SCENE_SCHEMA_VERSION {
        let file = format!("{}{SCENE}", folder(v, SCENE_SCHEMA_VERSION));
        assert_eq!(convert::scene(&raw(&file)?)?.from, v, "{file}");
    }
    Ok(())
}

#[test]
fn versions_without_a_step_are_refused_by_number() -> Result<(), Box<dyn Error>> {
    for v in [1, 4] {
        let plush = Plush::read(&version("neutral-plush.plush.json", v)?);
        assert!(
            matches!(plush, Err(PlushSpecError::UnsupportedSchemaVersion(n)) if i64::from(n) == v)
        );
        let outfit = PlushOutfit::from_json_str(&version("neutral-outfit.outfit.json", v)?);
        assert!(
            matches!(outfit, Err(PlushSpecError::UnsupportedSchemaVersion(n)) if i64::from(n) == v)
        );
        let converted = convert::plush(&version("neutral-plush.plush.json", v)?);
        assert!(matches!(
            converted,
            Err(PlushSpecError::UnsupportedSchemaVersion(_))
        ));
    }
    Ok(())
}

#[test]
fn only_a_version_outside_the_step_chain_is_refused_as_unsupported() {
    let kinds: [(Convert, u32, u32); 3] = [
        (convert::plush, OLDEST_CONVERTED, SUPPORTED_SCHEMA_VERSION),
        (convert::outfit, OLDEST_CONVERTED, SUPPORTED_SCHEMA_VERSION),
        (convert::scene, OLDEST_SCENE_CONVERTED, SCENE_SCHEMA_VERSION),
    ];
    for (read, oldest, current) in kinds {
        for v in (0..=current + 3).chain([u32::MAX]) {
            let got = read(&format!("{{\"schema_version\": {v}}}"));
            let refused = matches!(got, Err(PlushSpecError::UnsupportedSchemaVersion(n)) if n == v);
            assert_eq!(refused, v < oldest || v > current, "{v}: {got:?}");
        }
    }
}

#[test]
fn the_voice_hint_is_optional_and_carried_over() -> Result<(), Box<dyn Error>> {
    let silent = Plush::read(&without("neutral-plush.plush.json", "/voice", "tts_voice")?)?;
    assert_eq!(silent.spec().voice.tts_voice, None);
    let old = Plush::read(&raw("v2/neutral-plush.plush.json")?)?;
    let spec = old.spec();
    assert_eq!(spec.voice.tts_voice.as_deref(), Some("neutral_test"));
    assert!((spec.gait.pace - 0.62).abs() < f32::EPSILON);
    assert_eq!(spec.palette.shoe_accent, spec.palette.shoe_upper);
    assert_eq!(old, Plush::read(&raw("neutral-plush.plush.json")?)?);
    Ok(())
}

#[test]
fn a_look_left_out_is_refused_by_name() -> Result<(), Box<dyn Error>> {
    let plush = "neutral-plush.plush.json";
    for (at, key, want) in [
        ("/palette", "shoe_accent", "palette: `shoe_accent`"),
        ("/gait", "pace", "gait: `pace`"),
        ("/body/spaces/b", "scale", "space `b`: `scale`"),
        ("/rig/marks/eye", "scale", "mark `eye`: `scale`"),
        ("/body/parts/0", "layer", "part 0: `layer`"),
        ("/body/paint/skin/base", "emit", "material `skin`: `emit`"),
    ] {
        not_written(Plush::read(&without(plush, at, key)?), want);
    }
    let outfit = "neutral-outfit.outfit.json";
    let no_gloss = without(outfit, "/body/paint/crate/base", "gloss")?;
    not_written(
        PlushOutfit::from_json_str(&no_gloss),
        "material `crate`: `gloss`",
    );
    let no_scale = without(outfit, "/body/spaces/bt_{side}", "scale")?;
    not_written(convert::outfit(&no_scale), "space `bt_{side}`: `scale`");
    let partless = without(outfit, "/body/parts/0", "layer")?;
    PlushOutfit::from_json_str(&partless)?;
    Ok(())
}

#[test]
fn wearing_refuses_an_outfit_listing_a_plush_material() -> Result<(), Box<dyn Error>> {
    let plush = Plush::read(&raw("neutral-plush.plush.json")?)?;
    let mut tree: Value = serde_json::from_str(&raw("neutral-outfit.outfit.json")?)?;
    let skin = plush.spec().body.paint.get("skin").ok_or("skin")?;
    let paint = tree
        .pointer_mut("/body/paint")
        .and_then(Value::as_object_mut)
        .ok_or("paint")?;
    paint.insert("skin".into(), serde_json::json!({ "base": skin.base }));
    let listed = tree
        .pointer_mut("/body/materials")
        .and_then(Value::as_array_mut)
        .ok_or("materials")?;
    listed.push("skin".into());
    let outfit = PlushOutfit::from_json_str(&tree.to_string())?;
    assert!(matches!(
        plush.wearing(&outfit),
        Err(PlushSpecError::OutfitMaterialTaken { material }) if material == "skin"
    ));
    Ok(())
}

fn scratch(name: &str) -> Result<PathBuf, Box<dyn Error>> {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    if dir.exists() {
        fs::remove_dir_all(&dir)?;
    }
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn command(args: &[&Path]) -> Result<(Option<i32>, String), Box<dyn Error>> {
    let out = Command::new(env!("CARGO_BIN_EXE_plush-convert"))
        .args(args)
        .output()?;
    Ok((out.status.code(), String::from_utf8(out.stderr)?))
}

#[test]
fn the_command_rewrites_version_2_files_as_the_fixtures_and_then_changes_nothing()
-> Result<(), Box<dyn Error>> {
    let dir = scratch("convert-rewrite")?;
    let mut files = Vec::new();
    let old = KINDS.map(|(name, _)| (name, "v2/")).into_iter();
    let olds: Vec<(&str, &str)> = old
        .chain([(SCENE, "v1/"), ("studio.prop.json", "")])
        .collect();
    for (name, from) in &olds {
        let file = dir.join(name);
        fs::write(&file, raw(&format!("{from}{name}"))?)?;
        files.push(file);
    }
    let args: Vec<&Path> = files.iter().map(PathBuf::as_path).collect();
    for _ in 0..2 {
        assert_eq!(command(&args)?, (Some(0), String::new()));
        for (file, (name, _)) in files.iter().zip(&olds) {
            assert_eq!(fs::read_to_string(file)?, raw(name)?, "{name}");
        }
    }
    Ok(())
}

#[test]
fn check_names_each_file_not_at_its_current_version() -> Result<(), Box<dyn Error>> {
    let fixtures = spec_root().join("fixtures");
    let kinds = KINDS.map(|(n, _)| n);
    let others = [SCENE, "neutral-yard.scene.json", "neutral-block.prop.json"];
    let current: Vec<PathBuf> = kinds
        .iter()
        .chain(&others)
        .map(|n| fixtures.join(n))
        .collect();
    let mut old: Vec<PathBuf> = kinds.iter().map(|n| fixtures.join("v2").join(n)).collect();
    old.push(fixtures.join("v1").join(SCENE));
    let check = Path::new("--check");
    let mut args = vec![check];
    args.extend(current.iter().map(PathBuf::as_path));
    assert_eq!(command(&args)?, (Some(0), String::new()));
    args.extend(old.iter().map(PathBuf::as_path));
    let (code, said) = command(&args)?;
    assert_eq!(code, Some(1));
    let named: Vec<&str> = said.lines().collect();
    let want: Vec<String> = old
        .iter()
        .zip(["2, not 3", "2, not 3", "1, not 2"])
        .map(|(f, v)| format!("{}: version {v}", f.display()))
        .collect();
    assert_eq!(named, want);
    Ok(())
}

#[test]
fn a_key_the_schema_does_not_know_stops_the_command_by_name() -> Result<(), Box<dyn Error>> {
    let mut tree: Value = serde_json::from_str(&raw("neutral-plush.plush.json")?)?;
    tree.pointer_mut("/rig")
        .and_then(Value::as_object_mut)
        .ok_or("rig")?
        .insert("whiskers".into(), 3.into());
    let text = tree.to_string();
    assert!(matches!(
        convert::plush(&text),
        Err(PlushSpecError::UnknownKey { at }) if at == "/rig/whiskers"
    ));
    let file = scratch("convert-unknown")?.join("whiskers.plush.json");
    fs::write(&file, &text)?;
    let (code, said) = command(&[&file])?;
    assert_eq!(code, Some(1));
    assert!(said.contains("`/rig/whiskers`"), "{said}");
    assert_eq!(fs::read_to_string(&file)?, text);
    Ok(())
}
