use super::math::{
    V2, add, clamp, cross, ellipsoid, fract, heart, mix, round_cone, segment, smin, smoothstep,
    step, torus,
};
use super::noise::{bead_eye, eye_dir, sherpa, vnoise, worley};
use super::value::{Lanes, flag, inner, map, truth, zip, zip3};
use crate::rig::mat_vec;
use core::cmp::Ordering;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Op {
    Neg,
    Not,
    Add,
    Sub,
    Mul,
    Div,
    Less,
    AtMost,
    More,
    AtLeast,
    Equal,
    Unequal,
    Gather([usize; 3]),
    Local,
    Abs,
    Fract,
    Floor,
    Sqrt,
    Sin,
    Cos,
    Exp,
    Lin,
    Normalize,
    Min,
    Max,
    Pow,
    Step,
    Clamp,
    Mix,
    Smoothstep,
    Atan2,
    Length,
    Dot,
    Cross,
    EyeDir,
    Shape(Shape),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shape {
    Smin,
    Ellipsoid,
    RoundCone,
    Torus,
    Heart,
    Segment,
    Vnoise,
    Worley,
    Sherpa,
    BeadEye,
}

impl Op {
    pub(crate) const COPY: Self = Self::Gather([0, 1, 2]);

    pub(crate) fn operator(symbol: &str) -> Option<Self> {
        Some(match symbol {
            "+" => Self::Add,
            "-" => Self::Sub,
            "*" => Self::Mul,
            "/" => Self::Div,
            "<" => Self::Less,
            "<=" => Self::AtMost,
            ">" => Self::More,
            ">=" => Self::AtLeast,
            "==" => Self::Equal,
            "!=" => Self::Unequal,
            _ => return None,
        })
    }

    pub(crate) fn function(name: &str) -> Option<Self> {
        Some(match name {
            "abs" => Self::Abs,
            "fract" => Self::Fract,
            "floor" => Self::Floor,
            "sqrt" => Self::Sqrt,
            "sin" => Self::Sin,
            "cos" => Self::Cos,
            "exp" => Self::Exp,
            "lin" => Self::Lin,
            "normalize" => Self::Normalize,
            "min" => Self::Min,
            "max" => Self::Max,
            "pow" => Self::Pow,
            "step" => Self::Step,
            "clamp" => Self::Clamp,
            "mix" => Self::Mix,
            "smoothstep" => Self::Smoothstep,
            "atan2" => Self::Atan2,
            "length" => Self::Length,
            "dot" => Self::Dot,
            "cross" => Self::Cross,
            "eye_dir" => Self::EyeDir,
            _ => return Shape::named(name).map(Self::Shape),
        })
    }

    pub(crate) fn run(self, width: usize, a: impl Fn(usize) -> Lanes) -> Lanes {
        let one = |f: fn(f32) -> f32| map(width, a(0), f);
        let two = |f: fn(f32, f32) -> f32| zip(width, [a(0), a(1)], f);
        let three = |f: fn(f32, f32, f32) -> f32| zip3(width, [a(0), a(1), a(2)], f);
        let test = |f: fn(f32, f32) -> bool| flag(f(a(0)[0], a(1)[0]));
        match self {
            Self::Neg => one(|x| -x),
            Self::Not => flag(!truth(a(0))),
            Self::Add => two(|x, y| x + y),
            Self::Sub => two(|x, y| x - y),
            Self::Mul => two(|x, y| x * y),
            Self::Div => two(|x, y| x / y),
            Self::Less => test(|x, y| x < y),
            Self::AtMost => test(|x, y| x <= y),
            Self::More => test(|x, y| x > y),
            Self::AtLeast => test(|x, y| x >= y),
            Self::Equal => test(same),
            Self::Unequal => test(|x, y| !same(x, y)),
            Self::Gather([x, y, z]) => [lane(a(0), x), lane(a(1), y), lane(a(2), z)],
            Self::Local => add(mat_vec(&[a(1), a(2), a(3)], a(0)), a(4)),
            Self::Abs => one(f32::abs),
            Self::Fract => one(fract),
            Self::Floor => one(f32::floor),
            Self::Sqrt => one(f32::sqrt),
            Self::Sin => one(f32::sin),
            Self::Cos => one(f32::cos),
            Self::Exp => one(f32::exp),
            Self::Lin => one(|x| x.powf(2.2)),
            Self::Normalize => {
                let long = inner(width, a(0), a(0)).sqrt();
                map(width, a(0), |x| x / long)
            }
            Self::Min => two(f32::min),
            Self::Max => two(f32::max),
            Self::Pow => two(f32::powf),
            Self::Step => two(step),
            Self::Clamp => three(clamp),
            Self::Mix => three(mix),
            Self::Smoothstep => three(smoothstep),
            Self::Atan2 => two(f32::atan2),
            Self::Length => [inner(width, a(0), a(0)).sqrt(); 3],
            Self::Dot => [inner(width, a(0), a(1)); 3],
            Self::Cross => cross(a(0), a(1)),
            Self::EyeDir => eye_dir(a(0)[0], a(1), flat(a(2)), flat(a(3))),
            Self::Shape(shape) => [shape.run(a); 3],
        }
    }
}

impl Shape {
    fn named(name: &str) -> Option<Self> {
        Some(match name {
            "smin" => Self::Smin,
            "ellipsoid" => Self::Ellipsoid,
            "round_cone" => Self::RoundCone,
            "torus" => Self::Torus,
            "heart" => Self::Heart,
            "segment" => Self::Segment,
            "vnoise" => Self::Vnoise,
            "worley" => Self::Worley,
            "sherpa" => Self::Sherpa,
            "bead_eye" => Self::BeadEye,
            _ => return None,
        })
    }

    fn run(self, a: impl Fn(usize) -> Lanes) -> f32 {
        let f = |i| a(i)[0];
        match self {
            Self::Smin => smin(f(0), f(1), f(2)),
            Self::Ellipsoid => ellipsoid(a(0), a(1)),
            Self::RoundCone => round_cone(a(0), a(1), a(2), f(3), f(4)),
            Self::Torus => torus(a(0), f(1), f(2)),
            Self::Heart => heart(flat(a(0))),
            Self::Segment => segment(flat(a(0)), flat(a(1)), flat(a(2))),
            Self::Vnoise => vnoise(a(0)),
            Self::Worley => worley(a(0)),
            Self::Sherpa => sherpa(a(0), truth(a(1))),
            Self::BeadEye => bead_eye(a(0), a(1), f(2), f(3), f(4), f(5)),
        }
    }
}

fn same(x: f32, y: f32) -> bool {
    matches!(x.partial_cmp(&y), Some(Ordering::Equal))
}

fn flat(v: Lanes) -> V2 {
    [v[0], v[1]]
}

fn lane(v: Lanes, at: usize) -> f32 {
    v.get(at).copied().unwrap_or_default()
}
