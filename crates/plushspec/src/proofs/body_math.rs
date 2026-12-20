use crate::body::math::{clamp, fract, mix, sign, smoothstep, step};

use super::{any_finite, any_grid};

#[kani::proof]
#[kani::unwind(2)]
fn clamp_step_sign_exact_bounds() {
    let x = any_finite(-1e6, 1e6);
    let lo = any_finite(-1e6, 1e6);
    let hi = any_finite(-1e6, 1e6);
    kani::assume(lo <= hi);

    let c = clamp(x, lo, hi);
    let st = step(lo, x);
    let sg = sign(x);
    assert!(
        c.is_finite()
            && c >= lo
            && c <= hi
            && (st == 0.0 || st == 1.0)
            && (sg == -1.0 || sg == 0.0 || sg == 1.0)
            && sign(0.0) == 0.0
    );
}

#[kani::proof]
#[kani::unwind(2)]
fn smoothstep_and_fract_unit_bounds() {
    let e0 = any_grid(0.25);
    let span_idx: u8 = kani::any();
    kani::assume(span_idx < 4);
    let span = match span_idx {
        0 => -1.0,
        1 => -0.5,
        2 => 0.5,
        _ => 1.0,
    };
    let x = any_grid(0.25);
    let s = smoothstep(e0, e0 + span, x);
    let f = fract(x);
    let m = mix(e0, e0 + span, s);
    let lo = e0.min(e0 + span);
    let hi = e0.max(e0 + span);
    assert!(
        s.is_finite()
            && s >= 0.0
            && s <= 1.0
            && f.is_finite()
            && f >= 0.0
            && f < 1.0
            && m.is_finite()
            && m >= lo - 1e-4
            && m <= hi + 1e-4
    );
}
