use super::BodyError;
use super::builtins::named;
use super::expr::Expr;
use super::inputs;
use super::ir::Scope;
use std::collections::BTreeMap;

pub use super::builtins::{Builtin, FUNCTIONS};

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

    pub(crate) fn vector(n: usize) -> Self {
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

/// A prop's own names in register order: its point and the time of day (shapes §13).
pub const PROP_NAMES: [(&str, BodyType); 2] =
    [("p", BodyType::Vec3), ("time_of_day", BodyType::Float)];

/// The names every body expression may read before its own lets (BODY.md §3).
#[must_use]
pub fn base_env() -> BTreeMap<String, BodyType> {
    inputs::figure_names().into_iter().collect()
}

/// The names a prop's body may read before its own lets: its point and the time of day (shapes §13).
#[must_use]
pub fn prop_env() -> BTreeMap<String, BodyType> {
    inputs::prop_names().into_iter().collect()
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
    let names = env.iter().map(|(n, t)| (n.clone(), *t));
    Scope::of(names).compile(expr).map(|formula| formula.ty)
}

/// A function's result type for the given argument types.
pub fn function_result(f: &str, args: &[BodyType]) -> Result<BodyType, BodyError> {
    named(&FUNCTIONS, f)?.result(args)
}
