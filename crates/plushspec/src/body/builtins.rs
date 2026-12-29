use super::BodyError;
use super::math::{
    clamp, cross, ellipsoid, fract, heart, mix, round_cone, same, segment, smin, smoothstep, step,
    torus,
};
use super::noise::{bead_eye, eye_dir, sherpa, vnoise, worley};
use super::program::Args;
use super::typing::BodyType::{self, Bool, Float, Vec2, Vec3};
use super::typing::require;
use super::value::{Lanes, flag, inner, map, truth, zip, zip3};
use Cpu::{And, Choose, Gather, Or, Run};

#[derive(Debug)]
pub(crate) enum Takes {
    Exactly(&'static [BodyType], BodyType),
    Every(&'static str, BodyType, BodyType),
    Choice,
    One,
    Numbers,
    Alike(usize),
    Width(usize),
    Length,
    Dot,
}

#[derive(Debug)]
pub(crate) enum Cpu {
    Run(fn(usize, Args) -> Lanes),
    Gather,
    And,
    Or,
    Choose,
}

/// One function or operator of the body language (BODY.md §3): its types and its CPU code.
#[derive(Debug)]
pub struct Builtin {
    pub name: &'static str,
    pub(crate) takes: Takes,
    pub(crate) reads: &'static [&'static str],
    pub(crate) cpu: Cpu,
}

impl PartialEq for Builtin {
    fn eq(&self, other: &Self) -> bool {
        core::ptr::eq(self, other)
    }
}

const fn row(name: &'static str, takes: Takes, cpu: Cpu) -> Builtin {
    Builtin {
        name,
        takes,
        reads: &[],
        cpu,
    }
}

const fn reading(reads: &'static [&'static str], row: Builtin) -> Builtin {
    Builtin { reads, ..row }
}

/// Every function the body language knows; a name outside it does not type-check.
#[rustfmt::skip]
pub static FUNCTIONS: [Builtin; 33] = [
    row("abs", Takes::One, Run(|w, a| map(w, a.v(0), f32::abs))),
    row("fract", Takes::One, Run(|w, a| map(w, a.v(0), fract))),
    row("floor", Takes::One, Run(|w, a| map(w, a.v(0), f32::floor))),
    row("sqrt", Takes::One, Run(|w, a| map(w, a.v(0), f32::sqrt))),
    row("sin", Takes::One, Run(|w, a| map(w, a.v(0), f32::sin))),
    row("cos", Takes::One, Run(|w, a| map(w, a.v(0), f32::cos))),
    row("exp", Takes::One, Run(|w, a| map(w, a.v(0), f32::exp))),
    row("lin", Takes::One, Run(|w, a| map(w, a.v(0), |x| x.powf(2.2)))),
    row("normalize", Takes::One, Run(|w, a| zip(w, [a.v(0), long(w, a.v(0))], |x, l| x / l))),
    row("length", Takes::Length, Run(|w, a| long(w, a.v(0)))),
    row("dot", Takes::Dot, Run(|w, a| [inner(w, a.v(0), a.v(1)); 3])),
    row("vec2", Takes::Width(2), Gather),
    row("vec3", Takes::Width(3), Gather),
    row("cross", Takes::Exactly(&[Vec3, Vec3], Vec3), Run(|_, a| cross(a.v(0), a.v(1)))),
    row("atan2", Takes::Exactly(&[Float, Float], Float), Run(|_, a| zip(1, [a.v(0), a.v(1)], f32::atan2))),
    row("min", Takes::Alike(2), Run(|w, a| zip(w, [a.v(0), a.v(1)], f32::min))),
    row("max", Takes::Alike(2), Run(|w, a| zip(w, [a.v(0), a.v(1)], f32::max))),
    row("pow", Takes::Alike(2), Run(|w, a| zip(w, [a.v(0), a.v(1)], f32::powf))),
    row("step", Takes::Alike(2), Run(|w, a| zip(w, [a.v(0), a.v(1)], step))),
    row("clamp", Takes::Alike(3), Run(|w, a| zip3(w, [a.v(0), a.v(1), a.v(2)], clamp))),
    row("mix", Takes::Alike(3), Run(|w, a| zip3(w, [a.v(0), a.v(1), a.v(2)], mix))),
    row("smoothstep", Takes::Alike(3), Run(|w, a| zip3(w, [a.v(0), a.v(1), a.v(2)], smoothstep))),
    row("smin", Takes::Exactly(&[Float, Float, Float], Float), Run(|_, a| [smin(a.f(0), a.f(1), a.f(2)); 3])),
    row("ellipsoid", Takes::Exactly(&[Vec3, Vec3], Float), Run(|_, a| [ellipsoid(a.v(0), a.v(1)); 3])),
    row("round_cone", Takes::Exactly(&[Vec3, Vec3, Vec3, Float, Float], Float),
        Run(|_, a| [round_cone(a.v(0), a.v(1), a.v(2), a.f(3), a.f(4)); 3])),
    row("torus", Takes::Exactly(&[Vec3, Float, Float], Float), Run(|_, a| [torus(a.v(0), a.f(1), a.f(2)); 3])),
    row("heart", Takes::Exactly(&[Vec2], Float), Run(|_, a| [heart(a.flat(0)); 3])),
    row("segment", Takes::Exactly(&[Vec2, Vec2, Vec2], Float), Run(|_, a| [segment(a.flat(0), a.flat(1), a.flat(2)); 3])),
    row("vnoise", Takes::Exactly(&[Vec3], Float), Run(|_, a| [vnoise(a.v(0)); 3])),
    row("worley", Takes::Exactly(&[Vec3], Float), Run(|_, a| [worley(a.v(0)); 3])),
    row("sherpa", Takes::Exactly(&[Vec3, Bool], Float), Run(|_, a| [sherpa(a.v(0), truth(a.v(1))); 3])),
    reading(&["eye_kind", "blink"], row("bead_eye", Takes::Exactly(&[Vec3, Vec3, Float, Float], Float),
        Run(|_, a| [bead_eye(a.v(0), a.v(1), a.f(2), a.f(3), a.f(4), a.f(5)); 3]))),
    reading(&["look"], row("eye_dir", Takes::Exactly(&[Float, Vec3, Vec2], Vec3),
        Run(|_, a| eye_dir(a.f(0), a.v(1), a.flat(2), a.flat(3))))),
];

#[rustfmt::skip]
pub(crate) static PREFIX: [Builtin; 2] = [
    row("-", Takes::Numbers, Run(|w, a| map(w, a.v(0), |x| -x))),
    row("!", Takes::Every("`!`", Bool, Bool), Run(|_, a| flag(!truth(a.v(0))))),
];

#[rustfmt::skip]
pub(crate) static INFIX: [Builtin; 12] = [
    row("&&", Takes::Every("&&", Bool, Bool), And),
    row("||", Takes::Every("||", Bool, Bool), Or),
    row("<", Takes::Every("<", Float, Bool), Run(|_, a| flag(a.f(0) < a.f(1)))),
    row("<=", Takes::Every("<=", Float, Bool), Run(|_, a| flag(a.f(0) <= a.f(1)))),
    row(">", Takes::Every(">", Float, Bool), Run(|_, a| flag(a.f(0) > a.f(1)))),
    row(">=", Takes::Every(">=", Float, Bool), Run(|_, a| flag(a.f(0) >= a.f(1)))),
    row("==", Takes::Every("==", Float, Bool), Run(|_, a| flag(same(a.f(0), a.f(1))))),
    row("!=", Takes::Every("!=", Float, Bool), Run(|_, a| flag(!same(a.f(0), a.f(1))))),
    row("+", Takes::Numbers, Run(|w, a| zip(w, [a.v(0), a.v(1)], |x, y| x + y))),
    row("-", Takes::Numbers, Run(|w, a| zip(w, [a.v(0), a.v(1)], |x, y| x - y))),
    row("*", Takes::Numbers, Run(|w, a| zip(w, [a.v(0), a.v(1)], |x, y| x * y))),
    row("/", Takes::Numbers, Run(|w, a| zip(w, [a.v(0), a.v(1)], |x, y| x / y))),
];

pub(crate) static CHOICE: [Builtin; 1] = [row("?", Takes::Choice, Choose)];

fn long(width: usize, v: Lanes) -> Lanes {
    [inner(width, v, v).sqrt(); 3]
}

pub(crate) fn named(table: &'static [Builtin], name: &str) -> Result<&'static Builtin, BodyError> {
    table
        .iter()
        .find(|b| b.name == name)
        .ok_or_else(|| BodyError::UnknownFunction(name.to_string()))
}

impl Builtin {
    pub(crate) fn result(&self, args: &[BodyType]) -> Result<BodyType, BodyError> {
        let name = self.name;
        let refuse = |why: &str| Err(BodyError::Type(format!("`{name}` {why}")));
        match (&self.takes, args) {
            (Takes::Exactly(want, out), _) if args == *want => Ok(*out),
            (Takes::Exactly(want, _), _) => refuse(&format!("wants {want:?}, got {args:?}")),
            (Takes::Every(what, want, out), _) => {
                for t in args {
                    require(*t, *want, what)?;
                }
                Ok(*out)
            }
            (Takes::Choice, [c, a, b]) => {
                require(*c, Bool, "a `?` condition")?;
                require(*b, *a, "the two branches of `?`")
            }
            (Takes::One, [t]) if *t != Bool => Ok(*t),
            (Takes::One, _) => refuse("wants one number"),
            _ if args.contains(&Bool) => refuse("on a bool"),
            (Takes::Numbers, [a]) => Ok(*a),
            (Takes::Numbers, [a, b]) if a == b || *b == Float => Ok(*a),
            (Takes::Numbers, [Float, b]) => Ok(*b),
            (Takes::Numbers, [a, b]) => refuse(&format!("on a {a:?} and a {b:?}")),
            (Takes::Alike(n), _) if args.len() == *n => {
                let mut vectors = args.to_vec();
                vectors.retain(|t| *t != Float);
                vectors.dedup();
                match vectors.as_slice() {
                    [] => Ok(Float),
                    [one] => Ok(*one),
                    _ => refuse(&format!("mixes {vectors:?}")),
                }
            }
            (Takes::Width(n), _) if args.iter().map(|t| t.width()).sum::<usize>() == *n => {
                Ok(BodyType::vector(*n))
            }
            (Takes::Width(n), _) => refuse(&format!("wants {n} components")),
            (Takes::Length, [_]) => Ok(Float),
            (Takes::Dot, [a, b]) if a == b && *a != Float => Ok(Float),
            (Takes::Dot, [_, _]) => refuse("wants two vectors"),
            _ => Err(BodyError::UnknownFunction(name.to_string())),
        }
    }
}
