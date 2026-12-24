use crate::body::math::{len2, segment};

use super::any_small_coord;

fn any_v2() -> [f32; 2] {
    [any_small_coord(-4, 4, 0.25), any_small_coord(-4, 4, 0.25)]
}

#[kani::proof]
#[kani::unwind(2)]
fn len2_norm_bounds() {
    let v = any_v2();
    let l = len2(v);
    let (x, y) = (v[0].abs(), v[1].abs());
    assert!(
        l >= x.max(y)
            && l <= x + y
            && len2([-v[0], v[1]]) == l
            && len2([v[0], -v[1]]) == l
            && len2([0.0, 0.0]) == 0.0
    );
}

fn segment_holds(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> bool {
    let d = segment(p, a, b);
    let to_a = len2([p[0] - a[0], p[1] - a[1]]);
    d.is_finite()
        && d >= 0.0
        && d <= to_a + 1e-5
        && segment(a, a, b) == 0.0
        && segment(b, a, b) <= 1e-5
}

#[kani::proof]
#[kani::unwind(2)]
#[kani::solver(kissat)]
fn segment_ends_and_bound() {
    let p = [any_small_coord(-2, 2, 0.5), any_small_coord(-2, 2, 0.5)];
    let case: u8 = kani::any();
    assert!(match case {
        0 => segment_holds(p, [-1.05, -0.25], [1.05, -0.25]),
        1 => segment_holds(p, [1.0, 0.62], [-0.95, 0.0]),
        _ => segment_holds(p, [0.5, 0.5], [0.5, 0.5]),
    });
}
