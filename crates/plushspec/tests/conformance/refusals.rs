use super::{load_neutral_plush, spec_root};
use plushspec::{BodyError, Plush, PlushOutfit, PlushSpec, PlushSpecError};
use std::error::Error;
use std::fs;

fn raw(name: &str) -> Result<String, Box<dyn Error>> {
    Ok(fs::read_to_string(spec_root().join("fixtures").join(name))?)
}

#[test]
fn outfit_layers_onto_the_body() -> Result<(), Box<dyn Error>> {
    let base = load_neutral_plush()?;
    let outfit = PlushOutfit::from_json_str(&raw("neutral-outfit.outfit.json")?)?;
    let dressed = base.wearing(&outfit)?;
    let (base, dressed) = (base.spec(), dressed.spec());
    assert!((dressed.chalk - 0.5).abs() < f32::EPSILON);
    assert_eq!(dressed.palette.shoe_upper, [0.6, 0.35, 0.2]);
    assert_eq!(dressed.palette.fur, base.palette.fur);
    let at = |p: &PlushSpec| p.body.lets.iter().position(|e| e.name == "limb_{side}");
    assert_eq!(at(dressed), at(base), "a let replaces in place");
    let limb = dressed
        .body
        .lets
        .iter()
        .find(|e| e.name == "limb_{side}")
        .ok_or("limb")?;
    assert_eq!(limb.expr, "leg_{side}");
    let parts: Vec<&str> = dressed
        .body
        .parts
        .iter()
        .map(|p| p.material.as_str())
        .collect();
    assert_eq!(parts, ["skin", "boot", "boot", "eye", "eye", "crate"]);
    assert_eq!(dressed.body.materials, ["skin", "eye", "boot", "crate"]);
    assert_eq!(dressed.body.bound.len(), 2);
    let skin = dressed.body.paint.get("skin").ok_or("skin")?;
    let pads = skin
        .rules
        .iter()
        .find(|r| r.name.as_deref() == Some("pads"))
        .ok_or("pads")?;
    assert_eq!(pads.when.as_deref(), Some("1.0 < 0.0"));
    assert_eq!(
        skin.rules.len(),
        base.body.paint.get("skin").ok_or("base skin")?.rules.len()
    );
    assert_eq!(
        base,
        load_neutral_plush()?.spec(),
        "wearing leaves the base unchanged"
    );
    Ok(())
}

#[test]
fn outfit_refuses_unknown_keys_and_versions() -> Result<(), Box<dyn Error>> {
    let text = raw("neutral-outfit.outfit.json")?;
    let with_gait = text.replace(
        "\"display_name\": \"Boots\",",
        "\"display_name\": \"Boots\", \"gait\": {},",
    );
    assert_ne!(with_gait, text);
    assert!(PlushOutfit::from_json_str(&with_gait).is_err());
    let with_fur = text.replace("\"palette\": {", "\"palette\": { \"fur\": [1, 0, 0],");
    assert!(PlushOutfit::from_json_str(&with_fur).is_err());
    let old = text.replace("\"schema_version\": 3", "\"schema_version\": 1");
    assert!(matches!(
        PlushOutfit::from_json_str(&old),
        Err(PlushSpecError::UnsupportedSchemaVersion(1))
    ));
    Ok(())
}

#[test]
fn bad_recipes_are_refused() -> Result<(), Box<dyn Error>> {
    let text = raw("neutral-plush.plush.json")?;
    let short = text.replace(
        "\"hips\": [\n      0.0,\n      0.5,\n      0.0\n    ]",
        "\"hips\": [0, 0.5]",
    );
    assert_ne!(short, text);
    assert!(Plush::read(&short).is_err());
    let bad_name = text.replace("ellipsoid(b, ", "ellipsoid(nowhere, ");
    assert!(matches!(
        Plush::read(&bad_name),
        Err(PlushSpecError::Body(BodyError::UnknownName(n))) if n == "nowhere"
    ));
    let bad_bone = text.replace("\"bone\": \"hips\"", "\"bone\": \"wing\"");
    assert!(Plush::read(&bad_bone).is_err());
    let negative = text.replace("\"schema_version\": 3", "\"schema_version\": -1");
    assert!(matches!(
        Plush::read(&negative),
        Err(PlushSpecError::Json(_))
    ));
    let old = text.replace("\"schema_version\": 3", "\"schema_version\": 1");
    assert!(matches!(
        Plush::read(&old),
        Err(PlushSpecError::UnsupportedSchemaVersion(1))
    ));
    Ok(())
}
