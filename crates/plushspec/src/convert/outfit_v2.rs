use serde_json::{Value, json};

pub(super) fn step(tree: &mut Value) {
    if let Some(top) = tree.as_object_mut() {
        top.insert("schema_version".into(), json!(3));
    }
    if let Some(body) = tree.get_mut("body") {
        super::plush_v2::body_looks(body);
    }
}
