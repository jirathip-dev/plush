use serde_json::{Map, Value, json};

const FOCAL_LENGTH: f64 = 2.45;
const LAMP: [f64; 3] = [-1.38, 0.52, -0.76];
const CAMP_LAMP: [f64; 3] = [-1.25, 0.38, -0.58];
const LAMP_POWER: [f64; 3] = [0.75, 1.74, 2.55];

pub(super) fn step(tree: &mut Value) {
    let Some(top) = tree.as_object_mut() else {
        return;
    };
    top.insert("schema_version".into(), json!(2));
    let old = top
        .get("backdrop")
        .and_then(Value::as_str)
        .map(String::from);
    top.insert("backdrop".into(), json!({ "sky": sky() }));
    if let Some(name) = &old {
        top.insert(
            "props".into(),
            json!([{ "prop": name, "at": [0.0, 0.0, 0.0], "yaw": 0.0, "scale": 1.0, "shadowed": true }]),
        );
    }
    if let Some(camera) = top.get_mut("camera").and_then(Value::as_object_mut) {
        camera.insert("focal_length".into(), json!(FOCAL_LENGTH));
    }
    let lit = top
        .entry("lighting")
        .or_insert_with(|| Value::Object(Map::new()));
    if let (Some(lit), Value::Object(numbers)) = (lit.as_object_mut(), lighting(old.as_deref())) {
        lit.extend(numbers);
    }
}

fn sky() -> Value {
    json!({
        "day": [[0.76, 0.90, 0.98], [0.36, 0.66, 0.94]],
        "dusk": [[0.98, 0.56, 0.36], [0.24, 0.22, 0.48]],
        "night": [[0.08, 0.13, 0.26], [0.03, 0.05, 0.13]],
    })
}

fn lighting(backdrop: Option<&str>) -> Value {
    let (accent_pos, accent_power) = match backdrop {
        Some("studio") => (LAMP, [0.0; 3]),
        Some("outdoor") => (CAMP_LAMP, LAMP_POWER),
        _ => (LAMP, LAMP_POWER),
    };
    json!({
        "key_dir": [0.35, 0.82, 0.72],
        "accent_pos": accent_pos,
        "accent_color": [1.0, 0.68, 0.34],
        "accent_power": accent_power,
        "day_key": [1.22, 1.15, 1.05],
        "dusk_key": [1.24, 0.80, 0.56],
        "night_key": [0.42, 0.50, 0.72],
        "day_ambient": [0.40, 0.41, 0.46],
        "dusk_ambient": [0.30, 0.23, 0.28],
        "night_ambient": [0.14, 0.17, 0.28],
    })
}
