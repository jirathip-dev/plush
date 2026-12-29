use super::spec_root;
use serde_json::{Map, Value};
use std::error::Error;
use std::fs;

struct Checker<'a> {
    root: &'a Value,
}

fn type_ok(want: &str, v: &Value) -> bool {
    match want {
        "object" => v.is_object(),
        "array" => v.is_array(),
        "string" => v.is_string(),
        "number" => v.is_number(),
        "integer" => v.is_i64() || v.is_u64(),
        "boolean" => v.is_boolean(),
        _ => false,
    }
}

impl Checker<'_> {
    fn check(&self, s: &Value, v: &Value, at: &str) -> Result<(), String> {
        let fail = |why: &str| Err(format!("{at}: {why}"));
        if let Some(r) = s.get("$ref").and_then(Value::as_str) {
            let name = r.trim_start_matches("#/$defs/");
            let target = self.root.pointer(&format!("/$defs/{name}")).ok_or(r)?;
            return self.check(target, v, at);
        }
        if let Some(t) = s.get("type").and_then(Value::as_str)
            && !type_ok(t, v)
        {
            return fail(&format!("not {t}"));
        }
        if s.get("const").is_some_and(|c| c != v) {
            return fail("const");
        }
        if let Some(list) = s.get("enum").and_then(Value::as_array)
            && !list.contains(v)
        {
            return fail("enum");
        }
        bounds(s, v, at)?;
        if let Some(list) = s.get("oneOf").and_then(Value::as_array)
            && list
                .iter()
                .filter(|sub| self.check(sub, v, at).is_ok())
                .count()
                != 1
        {
            return fail("not exactly one of oneOf");
        }
        if let Some(o) = v.as_object() {
            self.object(s, o, at)?;
        }
        if let Some(a) = v.as_array() {
            self.array(s, a, at)?;
        }
        Ok(())
    }

    fn object(&self, s: &Value, o: &Map<String, Value>, at: &str) -> Result<(), String> {
        for key in s
            .get("required")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if !o.contains_key(key.as_str().unwrap_or_default()) {
                return Err(format!("{at}: missing {key}"));
            }
        }
        let props = s.get("properties").and_then(Value::as_object);
        for (k, v) in o {
            let here = format!("{at}.{k}");
            match (props.and_then(|p| p.get(k)), s.get("additionalProperties")) {
                (Some(sub), _) => self.check(sub, v, &here)?,
                (None, Some(Value::Bool(false))) => return Err(format!("{here}: not allowed")),
                (None, Some(sub)) if sub.is_object() => self.check(sub, v, &here)?,
                _ => {}
            }
        }
        Ok(())
    }

    fn array(&self, s: &Value, a: &[Value], at: &str) -> Result<(), String> {
        let prefix = s.get("prefixItems").and_then(Value::as_array);
        for (i, v) in a.iter().enumerate() {
            let here = format!("{at}[{i}]");
            if let Some(sub) = prefix.and_then(|p| p.get(i)).or(s.get("items")) {
                self.check(sub, v, &here)?;
            }
        }
        Ok(())
    }
}

fn bounds(s: &Value, v: &Value, at: &str) -> Result<(), String> {
    let n = |k: &str| s.get(k).and_then(Value::as_f64);
    if let Some(x) = v.as_f64() {
        let low = n("minimum").is_some_and(|m| x < m);
        let high = n("maximum").is_some_and(|m| x > m);
        let open = n("exclusiveMinimum").is_some_and(|m| x <= m);
        if low || high || open {
            return Err(format!("{at}: {x} out of range"));
        }
    }
    let len = v.as_str().map(str::len).or(v.as_array().map(Vec::len));
    if let Some(len) = len.and_then(|l| u64::try_from(l).ok()) {
        let u = |k: &str| s.get(k).and_then(Value::as_u64);
        let short = u("minItems").or(u("minLength")).is_some_and(|m| len < m);
        if short || u("maxItems").is_some_and(|m| len > m) {
            return Err(format!("{at}: length {len}"));
        }
    }
    Ok(())
}

pub fn json(path: &str) -> Result<Value, Box<dyn Error>> {
    Ok(serde_json::from_str(&fs::read_to_string(
        spec_root().join(path),
    )?)?)
}

fn set(doc: &mut Value, at: &str, key: &str, value: Value) -> Result<(), Box<dyn Error>> {
    let o = doc
        .pointer_mut(at)
        .and_then(Value::as_object_mut)
        .ok_or(at.to_string())?;
    o.insert(key.into(), value);
    Ok(())
}

pub fn validate(schema: &Value, doc: &Value) -> Result<(), String> {
    Checker { root: schema }.check(schema, doc, "$")
}

#[test]
fn fixtures_match_their_schemas() -> Result<(), Box<dyn Error>> {
    for (schema, fixture) in [
        ("plush", "neutral-plush.plush.json"),
        ("outfit", "neutral-outfit.outfit.json"),
        ("pose", "neutral-poses.poses.json"),
        ("scene", "neutral-scene.scene.json"),
        ("scene", "neutral-yard.scene.json"),
        ("prop", "neutral-block.prop.json"),
        ("prop", "studio.prop.json"),
        ("motion", "neutral-press.motion.json"),
    ] {
        let s = json(&format!("schemas/{schema}.schema.json"))?;
        validate(&s, &json(&format!("fixtures/{fixture}"))?)
            .map_err(|e| format!("{fixture}: {e}"))?;
    }
    Ok(())
}

#[test]
fn primitive_fixtures_cover_every_kind_and_match_the_schema() -> Result<(), Box<dyn Error>> {
    let schema = json("schemas/primitive.schema.json")?;
    let fixture = json("fixtures/sdf-conformance-v1.json")?;
    let cases = fixture
        .get("primitives")
        .and_then(Value::as_array)
        .ok_or("primitives")?;
    let mut seen = Vec::new();
    for case in cases {
        let shape = case.get("shape").ok_or("shape")?;
        validate(&schema, shape)
            .map_err(|e| format!("{}: {e}", case.get("name").unwrap_or(shape)))?;
        seen.extend(shape.get("kind").cloned());
    }
    let kinds = schema
        .pointer("/properties/kind/enum")
        .and_then(Value::as_array)
        .ok_or("kind enum")?;
    for kind in kinds {
        assert!(seen.contains(kind), "no fixture for {kind}");
    }
    let mut sphere = cases
        .first()
        .and_then(|c| c.get("shape"))
        .cloned()
        .ok_or("first shape")?;
    sphere.as_object_mut().ok_or("shape")?.remove("r");
    assert!(validate(&schema, &sphere).is_err(), "a sphere needs r");
    set(&mut sphere, "", "kind", "torus".into())?;
    assert!(validate(&schema, &sphere).is_err(), "unknown kind");
    Ok(())
}

#[test]
fn schemas_refuse_wrong_shapes() -> Result<(), Box<dyn Error>> {
    let outfit_schema = json("schemas/outfit.schema.json")?;
    let mut outfit = json("fixtures/neutral-outfit.outfit.json")?;
    set(&mut outfit, "", "gait", Value::Object(Map::new()))?;
    assert!(validate(&outfit_schema, &outfit).is_err());
    let plush_schema = json("schemas/plush.schema.json")?;
    let mut plush = json("fixtures/neutral-plush.plush.json")?;
    set(&mut plush, "", "schema_version", 1.into())?;
    assert!(validate(&plush_schema, &plush).is_err());
    let mut plush = json("fixtures/neutral-plush.plush.json")?;
    set(&mut plush, "/body/parts/0", "colour", "red".into())?;
    assert!(validate(&plush_schema, &plush).is_err());
    let prop_schema = json("schemas/prop.schema.json")?;
    let mut prop = json("fixtures/neutral-block.prop.json")?;
    set(&mut prop, "", "rig", Value::Object(Map::new()))?;
    assert!(validate(&prop_schema, &prop).is_err());
    let motion_schema = json("schemas/motion.schema.json")?;
    let mut motion = json("fixtures/neutral-press.motion.json")?;
    set(&mut motion, "/frames/1/marks/0", "pressed", 1.5.into())?;
    assert!(validate(&motion_schema, &motion).is_err());
    let scene_schema = json("schemas/scene.schema.json")?;
    let mut scene = json("fixtures/neutral-yard.scene.json")?;
    set(&mut scene, "", "backdrop", "studio".into())?;
    assert!(validate(&scene_schema, &scene).is_err());
    let pose_schema = json("schemas/pose.schema.json")?;
    let mut poses = json("fixtures/neutral-poses.poses.json")?;
    set(&mut poses, "/wave", "eyes", "squint".into())?;
    assert!(validate(&pose_schema, &poses).is_err());
    Ok(())
}
