use super::BodyError;
use super::expr::Expr;
use std::collections::BTreeMap;

/// The value types of the body language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BodyType {
    Float,
    Vec2,
    Vec3,
    Bool,
}

impl BodyType {
    #[must_use]
    pub fn width(self) -> usize {
        match self {
            Self::Float | Self::Bool => 1,
            Self::Vec2 => 2,
            Self::Vec3 => 3,
        }
    }

    fn vector(n: usize) -> Self {
        match n {
            1 => Self::Float,
            2 => Self::Vec2,
            _ => Self::Vec3,
        }
    }
}

pub const CHANNELS: [(&str, BodyType); 18] = [
    ("ear_L", BodyType::Float),
    ("ear_R", BodyType::Float),
    ("crest", BodyType::Float),
    ("blink", BodyType::Float),
    ("eye_kind", BodyType::Float),
    ("mouth", BodyType::Float),
    ("poke_at", BodyType::Vec3),
    ("poke", BodyType::Float),
    ("head_scale", BodyType::Float),
    ("fur_scale", BodyType::Float),
    ("eye_scale", BodyType::Float),
    ("blush_amount", BodyType::Float),
    ("blush_size", BodyType::Float),
    ("chalk_L", BodyType::Float),
    ("chalk_R", BodyType::Float),
    ("shoe_only", BodyType::Float),
    ("props", BodyType::Float),
    ("look", BodyType::Vec2),
];

pub const JOINTS: [&str; 10] = [
    "arm_root_L",
    "arm_root_R",
    "elbow_L",
    "elbow_R",
    "paw_L",
    "paw_R",
    "tail0",
    "tail1",
    "tail2",
    "tail3",
];

pub const PALETTE: [&str; 10] = [
    "fur",
    "belly",
    "inner_ear",
    "muzzle",
    "paw_pad",
    "blush",
    "stitch",
    "shoe_upper",
    "shoe_sole",
    "shoe_accent",
];

pub const BONES: [&str; 9] = [
    "root", "hips", "head", "leg.L", "leg.R", "shin.L", "shin.R", "shoe.L", "shoe.R",
];

/// The names every body expression may read before its own lets (BODY.md §3).
#[must_use]
pub fn base_env() -> BTreeMap<String, BodyType> {
    let mut env: BTreeMap<String, BodyType> = CHANNELS
        .iter()
        .map(|(n, t)| ((*n).to_string(), *t))
        .collect();
    env.insert("p".into(), BodyType::Vec3);
    for j in JOINTS {
        env.insert(j.into(), BodyType::Vec3);
    }
    for i in 0..4 {
        env.insert(format!("tail{i}_r"), BodyType::Float);
    }
    for key in PALETTE {
        env.insert(format!("palette.{key}"), BodyType::Vec3);
    }
    env
}

/// The names a prop's body may read before its own lets: its point and the time of day (shapes §13).
#[must_use]
pub fn prop_env() -> BTreeMap<String, BodyType> {
    [("p", BodyType::Vec3), ("time_of_day", BodyType::Float)]
        .into_iter()
        .map(|(n, t)| (n.to_string(), t))
        .collect()
}

pub(crate) fn require(t: BodyType, want: BodyType, what: &str) -> Result<BodyType, BodyError> {
    if t == want {
        Ok(t)
    } else {
        Err(BodyError::Type(format!(
            "{what} wants a {want:?}, got a {t:?}"
        )))
    }
}

/// Infers an expression's type (BODY.md §3) and refuses ill-typed expressions.
pub fn infer(expr: &Expr, env: &BTreeMap<String, BodyType>) -> Result<BodyType, BodyError> {
    match expr {
        Expr::Number(_) => Ok(BodyType::Float),
        Expr::Name(n) => env
            .get(n)
            .copied()
            .ok_or_else(|| BodyError::UnknownName(n.clone())),
        Expr::Swizzle(base, field) => {
            let t = infer(base, env)?;
            if matches!(t, BodyType::Bool | BodyType::Float) {
                return Err(BodyError::Type(format!("swizzle `.{field}` on a {t:?}")));
            }
            let max = field
                .chars()
                .filter_map(|c| "xyz".find(c))
                .max()
                .unwrap_or(0);
            if max >= t.width() {
                return Err(BodyError::Type(format!("`.{field}` reads past a {t:?}")));
            }
            Ok(BodyType::vector(field.len()))
        }
        Expr::Unary(op, a) => {
            let t = infer(a, env)?;
            if op == "!" {
                return require(t, BodyType::Bool, "`!`");
            }
            if t == BodyType::Bool {
                return Err(BodyError::Type("`-` on a bool".into()));
            }
            Ok(t)
        }
        Expr::Binary(op, a, b) => binary(op, infer(a, env)?, infer(b, env)?),
        Expr::Ternary(c, a, b) => {
            require(infer(c, env)?, BodyType::Bool, "a `?` condition")?;
            let ta = infer(a, env)?;
            require(infer(b, env)?, ta, "the two branches of `?`")
        }
        Expr::Call(f, args) => {
            let types = args
                .iter()
                .map(|a| infer(a, env))
                .collect::<Result<Vec<_>, _>>()?;
            function_result(f, &types)
        }
    }
}

fn binary(op: &str, a: BodyType, b: BodyType) -> Result<BodyType, BodyError> {
    match op {
        "&&" | "||" => {
            require(a, BodyType::Bool, op)?;
            require(b, BodyType::Bool, op)
        }
        "<" | "<=" | ">" | ">=" | "==" | "!=" => {
            require(a, BodyType::Float, op)?;
            require(b, BodyType::Float, op)?;
            Ok(BodyType::Bool)
        }
        _ => {
            if a == BodyType::Bool || b == BodyType::Bool {
                return Err(BodyError::Type(format!("`{op}` on a bool")));
            }
            if a == b || b == BodyType::Float {
                Ok(a)
            } else if a == BodyType::Float {
                Ok(b)
            } else {
                Err(BodyError::Type(format!("`{op}` on a {a:?} and a {b:?}")))
            }
        }
    }
}

/// Every function the body language knows; a name outside it does not type-check.
#[rustfmt::skip]
pub const FUNCTIONS: [&str; 33] = [
    "abs", "fract", "floor", "sqrt", "sin", "cos", "exp", "normalize", "lin", "atan2", "cross",
    "smin", "ellipsoid", "round_cone", "torus", "heart", "segment", "vnoise", "worley", "sherpa",
    "bead_eye", "eye_dir", "vec2", "vec3", "length", "dot", "min", "max", "pow", "step", "clamp",
    "mix", "smoothstep",
];

const SAME_AS_FIRST: [&str; 9] = [
    "abs",
    "fract",
    "floor",
    "sqrt",
    "sin",
    "cos",
    "exp",
    "normalize",
    "lin",
];

fn fixed(f: &str) -> Option<(&'static [BodyType], BodyType)> {
    use BodyType::{Bool, Float, Vec2, Vec3};
    Some(match f {
        "atan2" => (&[Float, Float], Float),
        "cross" => (&[Vec3, Vec3], Vec3),
        "smin" => (&[Float, Float, Float], Float),
        "ellipsoid" => (&[Vec3, Vec3], Float),
        "round_cone" => (&[Vec3, Vec3, Vec3, Float, Float], Float),
        "torus" => (&[Vec3, Float, Float], Float),
        "heart" => (&[Vec2], Float),
        "segment" => (&[Vec2, Vec2, Vec2], Float),
        "vnoise" | "worley" => (&[Vec3], Float),
        "sherpa" => (&[Vec3, Bool], Float),
        "bead_eye" => (&[Vec3, Vec3, Float, Float], Float),
        "eye_dir" => (&[Float, Vec3, Vec2], Vec3),
        _ => return None,
    })
}

/// A function's result type for the given argument types.
pub fn function_result(f: &str, args: &[BodyType]) -> Result<BodyType, BodyError> {
    if !FUNCTIONS.contains(&f) {
        return Err(BodyError::UnknownFunction(f.to_string()));
    }
    if let Some((want, out)) = fixed(f) {
        if args != want {
            return Err(BodyError::Type(format!(
                "`{f}` wants {want:?}, got {args:?}"
            )));
        }
        return Ok(out);
    }
    if SAME_AS_FIRST.contains(&f) {
        return match args {
            [t] if *t != BodyType::Bool => Ok(*t),
            _ => Err(BodyError::Type(format!("`{f}` wants one number"))),
        };
    }
    if args.contains(&BodyType::Bool) {
        return Err(BodyError::Type(format!("`{f}` on a bool")));
    }
    match (f, args.len()) {
        ("vec2" | "vec3", _) => {
            let width = if f == "vec2" { 2 } else { 3 };
            if args.iter().map(|t| t.width()).sum::<usize>() != width {
                return Err(BodyError::Type(format!("`{f}` wants {width} components")));
            }
            Ok(BodyType::vector(width))
        }
        ("length", 1) => Ok(BodyType::Float),
        ("dot", 2) => match args {
            [a, b] if a == b && *a != BodyType::Float => Ok(BodyType::Float),
            _ => Err(BodyError::Type("`dot` wants two vectors".into())),
        },
        ("min" | "max" | "pow" | "step", 2) | ("clamp" | "mix" | "smoothstep", 3) => {
            let mut vectors: Vec<BodyType> = args
                .iter()
                .copied()
                .filter(|t| *t != BodyType::Float)
                .collect();
            vectors.dedup();
            match vectors.as_slice() {
                [] => Ok(BodyType::Float),
                [one] => Ok(*one),
                _ => Err(BodyError::Type(format!("`{f}` mixes {vectors:?}"))),
            }
        }
        _ => Err(BodyError::UnknownFunction(f.to_string())),
    }
}
