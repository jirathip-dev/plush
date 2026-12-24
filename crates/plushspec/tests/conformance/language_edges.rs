use super::kernels::emitting;
use super::spec_root;
use plushspec::body::typing::{BodyType, FUNCTIONS, base_env, function_result, infer, prop_env};
use plushspec::{BodyError, Expr, Prop};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::error::Error;
use std::fs;

const FLOAT: BodyType = BodyType::Float;
const VEC2: BodyType = BodyType::Vec2;
const VEC3: BodyType = BodyType::Vec3;
const BOOL: BodyType = BodyType::Bool;

fn refusal(source: &str) -> String {
    match Expr::parse(source) {
        Err(e) => e.to_string(),
        Ok(e) => format!("read {e:?}"),
    }
}

#[test]
fn numbers_keep_every_spelling_whole() -> Result<(), BodyError> {
    for text in [
        "7", "0.50", ".5", "1.", "1e3", "1E3", "2.5e-3", "2.5e+3", "2E+13", "4e12",
    ] {
        assert_eq!(Expr::parse(text)?, Expr::Number(text.into()), "{text}");
        let spaced = format!(" {text}\t+ x ");
        let sum = Expr::Binary(
            "+".into(),
            Box::new(Expr::Number(text.into())),
            Box::new(Expr::Name("x".into())),
        );
        assert_eq!(Expr::parse(&spaced)?, sum, "{text}");
    }
    for broken in ["1e", "1e+", "2E-", "1ex"] {
        let want = format!("syntax: unexpected text after the expression in `{broken}`");
        assert_eq!(refusal(broken), want);
    }
    Ok(())
}

#[test]
fn names_hold_letters_digits_and_underscores() -> Result<(), BodyError> {
    for text in ["a", "_", "_a", "ear_L", "tail0_r", "a1b2", "palette"] {
        assert_eq!(Expr::parse(text)?, Expr::Name(text.into()), "{text}");
    }
    assert_eq!(Expr::parse("f()")?, Expr::Call("f".into(), Vec::new()));
    assert_eq!(
        Expr::parse("other.x")?,
        Expr::Swizzle(Box::new(Expr::Name("other".into())), "x".into())
    );
    Ok(())
}

#[test]
fn a_refused_text_is_quoted_with_the_reason() {
    for (source, why) in [
        ("a ? b", "expected `:`"),
        ("a ? b c", "expected `:`"),
        ("(a", "expected `)`"),
        ("f(1, 2", "expected `)` after the arguments"),
        ("f(1 2)", "expected `)` after the arguments"),
        ("", "expected a number, a name or `(`"),
        ("a + * b", "expected a number, a name or `(`"),
        ("a.", "expected a swizzle after `.`"),
        ("a.w", "`.w` is not a swizzle"),
        ("a.xyzx", "`.xyzx` is not a swizzle"),
        ("palette.(a)", "expected a palette key"),
        ("a b", "unexpected text after the expression"),
        ("a )", "unexpected text after the expression"),
    ] {
        assert_eq!(refusal(source), format!("syntax: {why} in `{source}`"));
    }
    assert_eq!(refusal("ab $ c"), "syntax: unexpected `$` at 3");
    assert_eq!(
        refusal("ab . "),
        "syntax: expected a swizzle after `.` in `ab . `"
    );
}

fn env() -> BTreeMap<String, BodyType> {
    [("v", VEC3), ("u", VEC2), ("f", FLOAT), ("b", BOOL)]
        .into_iter()
        .map(|(k, t)| (k.to_string(), t))
        .collect()
}

#[test]
fn every_well_typed_form_has_its_type() -> Result<(), BodyError> {
    let env = env();
    for (source, want) in [
        ("v.x", FLOAT),
        ("v.z", FLOAT),
        ("u.yx", VEC2),
        ("v.zyx", VEC3),
        ("-v", VEC3),
        ("!b", BOOL),
        ("b && b", BOOL),
        ("b || b", BOOL),
        ("f == f", BOOL),
        ("u + u", VEC2),
        ("f * u", VEC2),
        ("u * f", VEC2),
        ("b ? u : u", VEC2),
        ("b ? b : b", BOOL),
        ("abs(u)", VEC2),
        ("length(u)", FLOAT),
        ("dot(u, u)", FLOAT),
        ("vec2(f, f)", VEC2),
        ("vec3(f, u)", VEC3),
        ("min(f, f)", FLOAT),
        ("max(u, f)", VEC2),
        ("clamp(f, u, u)", VEC2),
        ("cross(v, v)", VEC3),
        ("eye_dir(f, v, u)", VEC3),
        ("sherpa(v, b)", FLOAT),
    ] {
        assert_eq!(infer(&Expr::parse(source)?, &env)?, want, "{source}");
    }
    Ok(())
}

#[test]
fn every_ill_typed_form_is_refused_with_its_reason() -> Result<(), BodyError> {
    let env = env();
    for (source, why) in [
        ("f.x", "swizzle `.x` on a Float"),
        ("b.x", "swizzle `.x` on a Bool"),
        ("u.z", "`.z` reads past a Vec2"),
        ("u.xz", "`.xz` reads past a Vec2"),
        ("!f", "`!` wants a Bool, got a Float"),
        ("-b", "`-` on a bool"),
        ("f && b", "&& wants a Bool, got a Float"),
        ("b || f", "|| wants a Bool, got a Float"),
        ("v < f", "< wants a Float, got a Vec3"),
        ("f >= v", ">= wants a Float, got a Vec3"),
        ("b + f", "`+` on a bool"),
        ("f + b", "`+` on a bool"),
        ("b * b", "`*` on a bool"),
        ("u - v", "`-` on a Vec2 and a Vec3"),
        ("f ? f : f", "a `?` condition wants a Bool, got a Float"),
        (
            "b ? f : v",
            "the two branches of `?` wants a Float, got a Vec3",
        ),
        ("abs(b)", "`abs` wants one number"),
        ("abs(f, f)", "`abs` wants one number"),
        ("min(b, f)", "`min` on a bool"),
        ("vec2(f)", "`vec2` wants 2 components"),
        ("vec2(v)", "`vec2` wants 2 components"),
        ("vec3(f, f)", "`vec3` wants 3 components"),
        ("dot(f, f)", "`dot` wants two vectors"),
        ("dot(u, v)", "`dot` wants two vectors"),
        ("max(u, v)", "`max` mixes [Vec2, Vec3]"),
        (
            "torus(v, f)",
            "`torus` wants [Vec3, Float, Float], got [Vec3, Float]",
        ),
    ] {
        let got = infer(&Expr::parse(source)?, &env);
        assert_eq!(got, Err(BodyError::Type(why.into())), "{source}");
    }
    for (name, count) in [
        ("length", 2),
        ("dot", 3),
        ("min", 3),
        ("clamp", 2),
        ("nope", 1),
    ] {
        assert_eq!(
            function_result(name, &vec![VEC3; count]),
            Err(BodyError::UnknownFunction(name.into()))
        );
    }
    Ok(())
}

#[test]
fn a_body_and_a_prop_may_read_the_names_body_md_3_lists() {
    let body = base_env();
    for (name, want) in [
        ("p", VEC3),
        ("blink", FLOAT),
        ("poke_at", VEC3),
        ("look", VEC2),
        ("paw_R", VEC3),
        ("tail3", VEC3),
        ("tail3_r", FLOAT),
        ("palette.shoe_sole", VEC3),
    ] {
        assert_eq!(body.get(name), Some(&want), "{name}");
    }
    let prop: Vec<(String, BodyType)> = prop_env().into_iter().collect();
    assert_eq!(prop, [("p".into(), VEC3), ("time_of_day".into(), FLOAT)]);
    assert_eq!([BOOL, FLOAT, VEC2, VEC3].map(BodyType::width), [1, 1, 2, 3]);
}

#[test]
fn a_body_that_does_not_type_check_is_refused_as_it_is_read() {
    for (emit, why) in [
        ("1.0", "body: type: emit wants a Vec3, got a Float"),
        ("nowhere", "body: unknown name: nowhere"),
        ("nope(1.0)", "body: unknown function: nope"),
        ("nope(nowhere)", "body: unknown name: nowhere"),
        ("vec3(1.2.3, 0.0, 0.0)", "body: syntax: bad number `1.2.3`"),
        (
            "vec3(1.0,",
            "body: syntax: expected a number, a name or `(` in `vec3(1.0,`",
        ),
    ] {
        let got = emitting(emit).map_or_else(|e| e.to_string(), |_| "read".into());
        assert_eq!(got, why);
    }
}

#[test]
fn an_eye_reads_its_channels_by_name_and_refuses_one_of_another_type() -> Result<(), BodyError> {
    let mut env = env();
    let eye = Expr::parse("bead_eye(v, v, f, f)")?;
    assert_eq!(infer(&eye, &env)?, FLOAT);
    env.insert("blink".into(), VEC3);
    let why = "blink wants a Float, got a Vec3".into();
    assert_eq!(infer(&eye, &env), Err(BodyError::Type(why)));
    Ok(())
}

#[test]
fn a_function_spells_its_wgsl_by_its_result_type() {
    let spelled = |name: &str, ty| {
        let row = FUNCTIONS.iter().find(|b| b.name == name);
        row.map(|b| b.wgsl(ty))
    };
    assert_eq!(spelled("normalize", FLOAT), Some("($0 / abs($0))"));
    assert_eq!(spelled("normalize", VEC3), Some("normalize($0)"));
    assert_eq!(spelled("sqrt", FLOAT), Some("sqrt($0)"));
}

#[test]
fn bodies_that_call_different_functions_differ() -> Result<(), Box<dyn Error>> {
    let calling = |f: &str| emitting(&format!("{f}(p, p)"));
    assert_eq!(calling("min")?, calling("min")?);
    assert_ne!(calling("min")?.body(), calling("max")?.body());
    Ok(())
}

#[test]
fn the_first_of_two_equal_parts_wins() -> Result<(), Box<dyn Error>> {
    let raw = fs::read_to_string(spec_root().join("fixtures/neutral-block.prop.json"))?;
    let mut tree: Value = serde_json::from_str(&raw)?;
    let part = |m: &str, d: &str| json!({ "material": m, "d": d, "layer": 0.0 });
    let base = tree.pointer("/body/paint/wood").cloned().ok_or("wood")?;
    *tree.get_mut("body").ok_or("body")? = json!({
        "materials": ["a", "b", "c"],
        "parts": [part("a", "2.0"), part("b", "1.0"), part("c", "1.0")],
        "paint": { "a": base, "b": base, "c": base },
    });
    let sample = Prop::read(&tree.to_string())?.sample([0.0; 3], 0.0)?;
    assert_eq!(sample.part, Some(1));
    Ok(())
}
