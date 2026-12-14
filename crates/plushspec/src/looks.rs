use crate::body::resolve::SURFACE_FIELDS;
use crate::error::PlushSpecError;
use serde_json::{Map, Value};

pub(crate) fn plush(tree: &Value) -> Result<(), PlushSpecError> {
    need(object(tree, "/palette"), "shoe_accent", || "palette".into())?;
    need(object(tree, "/gait"), "pace", || "gait".into())?;
    for (name, mark) in object(tree, "/rig/marks").into_iter().flatten() {
        need(mark.as_object(), "scale", || format!("mark `{name}`"))?;
    }
    let parts = tree.pointer("/body/parts").and_then(Value::as_array);
    for (i, part) in parts.into_iter().flatten().enumerate() {
        need(part.as_object(), "layer", || format!("part {i}"))?;
    }
    body(tree)
}

pub(crate) fn body(tree: &Value) -> Result<(), PlushSpecError> {
    for (name, space) in object(tree, "/body/spaces").into_iter().flatten() {
        need(space.as_object(), "scale", || format!("space `{name}`"))?;
    }
    let listed = tree.pointer("/body/materials").and_then(Value::as_array);
    for material in listed.into_iter().flatten().filter_map(Value::as_str) {
        let base = tree
            .pointer("/body/paint")
            .and_then(|p| p.get(material))
            .and_then(|p| p.get("base"));
        for (field, _) in SURFACE_FIELDS {
            if base.and_then(|b| b.get(field)).is_none() {
                return Err(written(&format!("material `{material}`"), field));
            }
        }
    }
    Ok(())
}

fn object<'a>(tree: &'a Value, at: &str) -> Option<&'a Map<String, Value>> {
    tree.pointer(at).and_then(Value::as_object)
}

fn need(
    holder: Option<&Map<String, Value>>,
    key: &str,
    owner: impl FnOnce() -> String,
) -> Result<(), PlushSpecError> {
    match holder {
        Some(h) if !h.contains_key(key) => Err(written(&owner(), key)),
        _ => Ok(()),
    }
}

fn written(owner: &str, key: &str) -> PlushSpecError {
    PlushSpecError::LookNotWritten {
        what: format!("{owner}: `{key}`"),
    }
}
