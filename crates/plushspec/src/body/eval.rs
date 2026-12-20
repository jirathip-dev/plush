use super::BodyError;
use super::expr::Expr;
use super::value::Value;
use core::cmp::Ordering;
use std::collections::BTreeMap;

pub(crate) type Env = BTreeMap<String, Value>;

pub(crate) fn eval(expr: &Expr, env: &Env) -> Result<Value, BodyError> {
    match expr {
        Expr::Number(n) => n
            .parse::<f32>()
            .map(Value::F)
            .map_err(|_| BodyError::Syntax(format!("bad number `{n}`"))),
        Expr::Name(n) => env
            .get(n)
            .copied()
            .ok_or_else(|| BodyError::UnknownName(n.clone())),
        Expr::Swizzle(base, field) => {
            let c = eval(base, env)?.components();
            let picked = field
                .chars()
                .map(|ch| {
                    "xyz"
                        .find(ch)
                        .and_then(|i| c.get(i).copied())
                        .ok_or_else(|| BodyError::Type(format!("`.{field}`")))
                })
                .collect::<Result<Vec<_>, _>>()?;
            Value::from_components(&picked)
        }
        Expr::Unary(op, a) => {
            let v = eval(a, env)?;
            if op == "!" {
                Ok(Value::B(!v.boolean()?))
            } else {
                v.map(|x| -x)
            }
        }
        Expr::Ternary(c, a, b) => {
            if eval(c, env)?.boolean()? {
                eval(a, env)
            } else {
                eval(b, env)
            }
        }
        Expr::Binary(op, a, b) => binary(op, a, b, env),
        Expr::Call(f, args) => {
            let values = args
                .iter()
                .map(|a| eval(a, env))
                .collect::<Result<Vec<_>, _>>()?;
            super::calls::call(f, &values, env)
        }
    }
}

fn binary(op: &str, a: &Expr, b: &Expr, env: &Env) -> Result<Value, BodyError> {
    match op {
        "&&" => Ok(Value::B(
            eval(a, env)?.boolean()? && eval(b, env)?.boolean()?,
        )),
        "||" => Ok(Value::B(
            eval(a, env)?.boolean()? || eval(b, env)?.boolean()?,
        )),
        _ => {
            let (x, y) = (eval(a, env)?, eval(b, env)?);
            let cmp = |f: fn(f32, f32) -> bool| Ok(Value::B(f(x.float()?, y.float()?)));
            match op {
                "<" => cmp(|p, q| p < q),
                "<=" => cmp(|p, q| p <= q),
                ">" => cmp(|p, q| p > q),
                ">=" => cmp(|p, q| p >= q),
                "==" => cmp(|p, q| matches!(p.partial_cmp(&q), Some(Ordering::Equal))),
                "!=" => cmp(|p, q| !matches!(p.partial_cmp(&q), Some(Ordering::Equal))),
                "+" => x.zip(y, |p, q| p + q),
                "-" => x.zip(y, |p, q| p - q),
                "*" => x.zip(y, |p, q| p * q),
                "/" => x.zip(y, |p, q| p / q),
                _ => Err(BodyError::Syntax(format!("unknown operator `{op}`"))),
            }
        }
    }
}
