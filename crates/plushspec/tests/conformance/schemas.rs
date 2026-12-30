use super::{Checked, here, tree};
use serde_json::{Map, Value};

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

pub fn json(path: &str) -> Checked<Value> {
    Ok(serde_json::from_str(&here(&format!("spec/{path}"))?)?)
}

fn set(doc: &mut Value, at: &str, key: &str, value: Value) -> Checked {
    let holder = doc.pointer_mut(at).and_then(Value::as_object_mut);
    holder.ok_or(at)?.insert(key.into(), value);
    Ok(())
}

pub fn validate(schema: &Value, doc: &Value) -> Result<(), String> {
    Checker { root: schema }.check(schema, doc, "$")
}

#[test]
fn fixtures_match_their_schemas() -> Checked {
    for (schema, fixture) in [
        ("pose", "neutral-poses.poses.json"),
        ("motion", "neutral-press.motion.json"),
    ] {
        let s = json(&format!("schemas/{schema}.schema.json"))?;
        validate(&s, &json(&format!("fixtures/{fixture}"))?)
            .map_err(|e| format!("{fixture}: {e}"))?;
    }
    Ok(())
}

#[test]
fn schemas_refuse_wrong_shapes() -> Checked {
    for (schema, fixture, at, key, value) in [
        (
            "motion",
            "neutral-press.motion",
            "/frames/1/marks/0",
            "pressed",
            1.5.into(),
        ),
        (
            "pose",
            "neutral-poses.poses",
            "/wave",
            "eyes",
            "squint".into(),
        ),
        (
            "pose",
            "neutral-poses.poses",
            "/wave",
            "body",
            "round".into(),
        ),
    ] {
        let mut doc = tree(&format!("{fixture}.json"))?;
        set(&mut doc, at, key, value)?;
        let schema = json(&format!("schemas/{schema}.schema.json"))?;
        assert!(validate(&schema, &doc).is_err(), "{fixture}: {key}");
    }
    Ok(())
}
