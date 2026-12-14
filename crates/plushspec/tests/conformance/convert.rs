use super::spec_root;
use plushspec::convert::{self, Converted, OLDEST_CONVERTED};
use plushspec::{PlushOutfit, PlushSpec, PlushSpecError, SUPPORTED_SCHEMA_VERSION};
use serde_json::Value;
use std::error::Error;
use std::fs;

type Convert = fn(&str) -> Result<Converted, PlushSpecError>;

const KINDS: [(&str, Convert); 2] = [
    ("neutral-plush.plush.json", convert::plush),
    ("neutral-outfit.outfit.json", convert::outfit),
];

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

#[test]
fn every_converted_version_has_its_fixtures_and_step() -> Result<(), Box<dyn Error>> {
    for v in OLDEST_CONVERTED..=SUPPORTED_SCHEMA_VERSION {
        let folder = if v == SUPPORTED_SCHEMA_VERSION {
            String::new()
        } else {
            format!("v{v}/")
        };
        for (name, step) in KINDS {
            assert_eq!(
                step(&raw(&format!("{folder}{name}"))?)?.from,
                v,
                "{folder}{name}"
            );
        }
    }
    Ok(())
}

#[test]
fn versions_without_a_step_are_refused_by_number() -> Result<(), Box<dyn Error>> {
    for v in [1, 4] {
        let plush = PlushSpec::from_json_str(&version("neutral-plush.plush.json", v)?);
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
fn the_voice_hint_is_optional_and_carried_over() -> Result<(), Box<dyn Error>> {
    let silent =
        PlushSpec::from_json_str(&without("neutral-plush.plush.json", "/voice", "tts_voice")?)?;
    assert_eq!(silent.voice.tts_voice, None);
    let old = PlushSpec::from_json_str(&raw("v2/neutral-plush.plush.json")?)?;
    assert_eq!(old.voice.tts_voice.as_deref(), Some("neutral_test"));
    assert!((old.gait.pace - 0.62).abs() < f32::EPSILON);
    assert_eq!(old.palette.shoe_accent, old.palette.shoe_upper);
    assert_eq!(
        old,
        PlushSpec::from_json_str(&raw("neutral-plush.plush.json")?)?
    );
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
        not_written(PlushSpec::from_json_str(&without(plush, at, key)?), want);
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
    let plush = PlushSpec::from_json_str(&raw("neutral-plush.plush.json")?)?;
    let mut tree: Value = serde_json::from_str(&raw("neutral-outfit.outfit.json")?)?;
    let skin = plush.body.paint.get("skin").ok_or("skin")?;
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
