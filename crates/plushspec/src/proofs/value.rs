use crate::body::Value;

use super::any_finite;

fn any_value() -> Value {
    let tag: u8 = kani::any();
    kani::assume(tag < 4);
    match tag {
        0 => Value::F(any_finite(-1e6, 1e6)),
        1 => Value::V2([any_finite(-1e6, 1e6), any_finite(-1e6, 1e6)]),
        2 => Value::V3([
            any_finite(-1e6, 1e6),
            any_finite(-1e6, 1e6),
            any_finite(-1e6, 1e6),
        ]),
        _ => Value::B(kani::any()),
    }
}

#[kani::proof]
#[kani::unwind(6)]
fn body_value_components_roundtrip() {
    let v = any_value();
    let comps = v.components();
    let width_ok = comps.len() == v.width() && (1..=3).contains(&v.width());
    let expected_rt = match v {
        Value::B(flag) => Value::F(if flag { 1.0 } else { 0.0 }),
        other => other,
    };
    let rt_ok = matches!(Value::from_components(&comps), Ok(out) if out == expected_rt);
    assert!(width_ok && rt_ok);
}
