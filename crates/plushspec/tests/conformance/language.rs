use super::load_neutral_plush;
use plushspec::body::typing::{BodyType, infer};
use plushspec::{BodyError, Expr};
use std::collections::BTreeMap;
use std::error::Error;

fn n(s: &str) -> Expr {
    Expr::Name(s.into())
}

fn num(s: &str) -> Expr {
    Expr::Number(s.into())
}

fn bin(op: &str, a: Expr, b: Expr) -> Expr {
    Expr::Binary(op.into(), Box::new(a), Box::new(b))
}

#[test]
fn parser_follows_c_precedence_and_keeps_lexemes() -> Result<(), BodyError> {
    assert_eq!(
        Expr::parse("a + b * 2")?,
        bin("+", n("a"), bin("*", n("b"), num("2")))
    );
    let neg = Expr::Unary(
        "-".into(),
        Box::new(Expr::Swizzle(Box::new(n("x")), "y".into())),
    );
    assert_eq!(Expr::parse("-x.y * 0.50")?, bin("*", neg, num("0.50")));
    let cond = bin(
        "||",
        bin(
            "&&",
            bin("<", n("a"), num("1e3")),
            Expr::Unary("!".into(), Box::new(n("b"))),
        ),
        n("c"),
    );
    let tail = Expr::Ternary(Box::new(n("e")), Box::new(n("f")), Box::new(n("g")));
    let want = Expr::Ternary(Box::new(cond), Box::new(n("d")), Box::new(tail));
    assert_eq!(Expr::parse("a < 1e3 && !b || c ? d : e ? f : g")?, want);
    let pal = Expr::Swizzle(Box::new(n("palette.fur")), "xy".into());
    assert_eq!(Expr::parse("palette.fur.xy")?, pal);
    assert_eq!(
        Expr::parse("f(1, (2))")?,
        Expr::Call("f".into(), vec![num("1"), num("2")])
    );
    Ok(())
}

#[test]
fn parser_refuses_bad_text() {
    for bad in ["a +", "f(1,", "a.w", "1 @ 2", "(a", "a ? b", "a b"] {
        assert!(
            matches!(Expr::parse(bad), Err(BodyError::Syntax(_))),
            "{bad}"
        );
    }
}

#[test]
fn typer_infers_and_refuses() -> Result<(), BodyError> {
    let env: BTreeMap<String, BodyType> = [
        ("v", BodyType::Vec3),
        ("u", BodyType::Vec2),
        ("f", BodyType::Float),
        ("b", BodyType::Bool),
    ]
    .into_iter()
    .map(|(k, t)| (k.to_string(), t))
    .collect();
    let ty = |s: &str| infer(&Expr::parse(s)?, &env);
    assert_eq!(ty("v * 2.0 + v")?, BodyType::Vec3);
    assert_eq!(ty("v.xy")?, BodyType::Vec2);
    assert_eq!(ty("mix(v, v, f)")?, BodyType::Vec3);
    assert_eq!(ty("vec3(u, f)")?, BodyType::Vec3);
    assert_eq!(ty("f < 1.0 && b")?, BodyType::Bool);
    for bad in [
        "v + u",
        "u.z",
        "f.x",
        "b + 1.0",
        "v < 1.0",
        "b ? v : f",
        "length(b)",
        "vec3(f)",
    ] {
        assert!(ty(bad).is_err(), "{bad}");
    }
    assert_eq!(ty("missing"), Err(BodyError::UnknownName("missing".into())));
    assert_eq!(
        ty("nope(f)"),
        Err(BodyError::UnknownFunction("nope".into()))
    );
    Ok(())
}

#[test]
fn sides_expand_left_then_right() -> Result<(), Box<dyn Error>> {
    let plush = load_neutral_plush()?;
    let body = plush.body();
    let names: Vec<&str> = body.lets.iter().map(|l| l.name.as_str()).collect();
    let left = names.iter().position(|x| *x == "leg_L").ok_or("leg_L")?;
    assert_eq!(names.get(left + 1), Some(&"leg_R"));
    assert!(
        body.spaces
            .iter()
            .any(|s| s.name == "l_R" && s.bone == "leg.R")
    );
    assert_eq!(body.paints.first().ok_or("skin")?.rules.len(), 8);
    Ok(())
}
