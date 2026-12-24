use super::spec_root;
use plushspec::{PlushPrimitive, PlushSpecError};
use serde_json::Value;
use std::error::Error;
use std::fs;

fn needs(kind: &str) -> &'static [&'static str] {
    match kind {
        "sphere" => &["center", "r"],
        "ellipsoid" => &["center", "radii"],
        "roundBox" => &["center", "half_extents", "r"],
        "capsule" => &["a", "b", "r"],
        "roundCone" => &["a", "b", "r1", "r2"],
        "cylinder" => &["center", "r", "h"],
        _ => &[],
    }
}

#[test]
fn a_primitive_without_a_field_math_md_3_requires_is_refused_by_name() -> Result<(), Box<dyn Error>>
{
    let raw = fs::read_to_string(spec_root().join("fixtures/kernel-conformance-v1.json"))?;
    let tree: Value = serde_json::from_str(&raw)?;
    let cases = tree.get("primitives").and_then(Value::as_array);
    for shape in cases
        .ok_or("primitives")?
        .iter()
        .filter_map(|c| c.get("shape"))
    {
        let whole: PlushPrimitive = serde_json::from_value(shape.clone())?;
        whole.validate()?;
        let kind = shape.get("kind").and_then(Value::as_str).ok_or("kind")?;
        assert_ne!(needs(kind).len(), 0, "{kind}");
        for name in needs(kind) {
            let mut short = shape.clone();
            short.as_object_mut().ok_or("shape")?.remove(*name);
            let read: PlushPrimitive = serde_json::from_value(short)?;
            let got = read.validate();
            assert!(
                matches!(&got, Err(PlushSpecError::MissingPrimitiveField { id, field }) if id == "case" && field == name),
                "{kind} without {name}: {got:?}"
            );
            let said = got.map_or_else(|e| e.to_string(), |()| String::new());
            assert_eq!(
                said,
                format!("primitive `case` is missing required field `{name}`")
            );
        }
    }
    Ok(())
}
