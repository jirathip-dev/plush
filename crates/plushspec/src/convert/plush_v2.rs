use serde_json::{Map, Value, json};

const SURFACE: [(&str, &str); 6] = [
    ("alb", "vec3(0.5, 0.5, 0.5)"),
    ("spec", "0.0"),
    ("gloss", "8.0"),
    ("wrap", "0.0"),
    ("sheen", "0.0"),
    ("emit", "vec3(0.0, 0.0, 0.0)"),
];
const PACE: f64 = 0.62;

pub(super) fn step(tree: &mut Value) {
    if let Some(top) = tree.as_object_mut() {
        top.insert("schema_version".into(), json!(3));
    }
    if let Some(palette) = tree.get_mut("palette").and_then(Value::as_object_mut)
        && let Some(upper) = palette.get("shoe_upper").cloned()
    {
        palette.entry("shoe_accent").or_insert(upper);
    }
    if let Some(voice) = tree.get_mut("voice").and_then(Value::as_object_mut)
        && let Some(hint) = voice.remove("default_tts_voice")
    {
        voice.insert("tts_voice".into(), hint);
    }
    if let Some(gait) = tree.get_mut("gait").and_then(Value::as_object_mut) {
        gait.entry("pace").or_insert(json!(PACE));
    }
    if let Some(marks) = tree
        .pointer_mut("/rig/marks")
        .and_then(Value::as_object_mut)
    {
        marks.values_mut().for_each(scaled);
    }
    if let Some(parts) = tree
        .pointer_mut("/body/parts")
        .and_then(Value::as_array_mut)
    {
        for (i, part) in (0_u32..).zip(parts) {
            if let Some(part) = part.as_object_mut() {
                part.entry("layer").or_insert(json!(f64::from(i) * 10.0));
            }
        }
    }
    if let Some(body) = tree.get_mut("body") {
        body_looks(body);
    }
}

pub(super) fn body_looks(body: &mut Value) {
    if let Some(spaces) = body.get_mut("spaces").and_then(Value::as_object_mut) {
        spaces.values_mut().for_each(scaled);
    }
    let listed: Vec<String> = body
        .get("materials")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|m| m.as_str().map(String::from))
        .collect();
    let Some(body) = body.as_object_mut() else {
        return;
    };
    let paint = body
        .entry("paint")
        .or_insert_with(|| Value::Object(Map::new()));
    let Some(paint) = paint.as_object_mut() else {
        return;
    };
    for material in listed {
        let entry = paint
            .entry(material)
            .or_insert_with(|| Value::Object(Map::new()));
        let Some(base) = entry
            .as_object_mut()
            .map(|e| e.entry("base").or_insert_with(|| Value::Object(Map::new())))
        else {
            continue;
        };
        if let Some(base) = base.as_object_mut() {
            for (field, value) in SURFACE {
                base.entry(field).or_insert(json!(value));
            }
        }
    }
}

fn scaled(holder: &mut Value) {
    if let Some(holder) = holder.as_object_mut() {
        holder.entry("scale").or_insert(json!(1.0));
    }
}
