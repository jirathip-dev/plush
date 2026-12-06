use super::BodyError;
use super::eval::Env;
use super::math::{
    clamp, cross, ellipsoid, fract, heart, mix, round_cone, segment, smin, smoothstep, step, torus,
};
use super::noise::{bead_eye, eye_dir, sherpa, vnoise, worley};
use super::value::Value;

fn arg(values: &[Value], i: usize) -> Result<Value, BodyError> {
    values
        .get(i)
        .copied()
        .ok_or_else(|| BodyError::Type(format!("missing argument {i}")))
}

fn channel(env: &Env, name: &str) -> Result<f32, BodyError> {
    env.get(name).copied().unwrap_or(Value::F(0.0)).float()
}

pub(crate) fn call(name: &str, values: &[Value], env: &Env) -> Result<Value, BodyError> {
    let a = |i| arg(values, i);
    match name {
        "abs" => a(0)?.map(f32::abs),
        "fract" => a(0)?.map(fract),
        "floor" => a(0)?.map(f32::floor),
        "sqrt" => a(0)?.map(f32::sqrt),
        "sin" => a(0)?.map(f32::sin),
        "cos" => a(0)?.map(f32::cos),
        "exp" => a(0)?.map(f32::exp),
        "lin" => a(0)?.map(|x| x.powf(2.2)),
        "normalize" => {
            let c = a(0)?.components();
            let len = c.iter().map(|x| x * x).sum::<f32>().sqrt();
            a(0)?.map(|x| x / len)
        }
        "min" => a(0)?.zip(a(1)?, f32::min),
        "max" => a(0)?.zip(a(1)?, f32::max),
        "pow" => a(0)?.zip(a(1)?, f32::powf),
        "step" => a(0)?.zip(a(1)?, step),
        "clamp" => a(0)?.zip3(a(1)?, a(2)?, clamp),
        "mix" => a(0)?.zip3(a(1)?, a(2)?, mix),
        "smoothstep" => a(0)?.zip3(a(1)?, a(2)?, smoothstep),
        "atan2" => Ok(Value::F(a(0)?.float()?.atan2(a(1)?.float()?))),
        "length" => Ok(Value::F(
            a(0)?.components().iter().map(|x| x * x).sum::<f32>().sqrt(),
        )),
        "dot" => {
            let (lhs, rhs) = (a(0)?.components(), a(1)?.components());
            Ok(Value::F(lhs.iter().zip(&rhs).map(|(x, y)| x * y).sum()))
        }
        "cross" => Ok(Value::V3(cross(a(0)?.vec3()?, a(1)?.vec3()?))),
        "vec2" | "vec3" => {
            let c: Vec<f32> = values.iter().flat_map(|x| x.components()).collect();
            Value::from_components(&c)
        }
        _ => shapes(name, values, env),
    }
}

fn shapes(f: &str, v: &[Value], env: &Env) -> Result<Value, BodyError> {
    let a = |i| arg(v, i);
    let fl = |i| a(i)?.float();
    let v3 = |i| a(i)?.vec3();
    let v2 = |i| a(i)?.vec2();
    let x = match f {
        "smin" => smin(fl(0)?, fl(1)?, fl(2)?),
        "ellipsoid" => ellipsoid(v3(0)?, v3(1)?),
        "round_cone" => round_cone(v3(0)?, v3(1)?, v3(2)?, fl(3)?, fl(4)?),
        "torus" => torus(v3(0)?, fl(1)?, fl(2)?),
        "heart" => heart(v2(0)?),
        "segment" => segment(v2(0)?, v2(1)?, v2(2)?),
        "vnoise" => vnoise(v3(0)?),
        "worley" => worley(v3(0)?),
        "sherpa" => sherpa(v3(0)?, a(1)?.boolean()?),
        "bead_eye" => {
            let (kind, blink) = (channel(env, "eye_kind")?, channel(env, "blink")?);
            bead_eye(v3(0)?, v3(1)?, fl(2)?, fl(3)?, kind, blink)
        }
        "eye_dir" => {
            let look = env
                .get("look")
                .copied()
                .unwrap_or(Value::V2([0.0; 2]))
                .vec2()?;
            return Ok(Value::V3(eye_dir(fl(0)?, v3(1)?, v2(2)?, look)));
        }
        _ => return Err(BodyError::UnknownFunction(f.to_string())),
    };
    Ok(Value::F(x))
}
