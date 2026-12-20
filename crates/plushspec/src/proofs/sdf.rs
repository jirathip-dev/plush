use crate::sdf::{Vec3, sd_sphere, smin};

use super::{any_grid, any_pos_small, any_small_coord};

fn any_smin_k() -> f32 {
    let idx: u8 = kani::any();
    kani::assume(idx < 6);
    match idx {
        0 => -1.0,
        1 => 0.0,
        2 => 0.125,
        3 => 0.25,
        4 => 0.5,
        _ => 1.0,
    }
}

#[kani::proof]
#[kani::unwind(2)]
fn smin_bounds_and_algebra() {
    let a = any_grid(0.25);
    let b = any_grid(0.25);
    let k = any_smin_k();

    let res = smin(a, b, k);
    let hard = a.min(b);

    let ok = if k <= 0.0 {
        res == hard
    } else {
        let bounded = res.is_finite() && res <= hard + 1e-4 && res >= hard - 0.25 * k - 1e-4;
        let far_exact = (a - b).abs() < k || (res - hard).abs() <= 1e-4;
        bounded && far_exact
    };
    assert!(ok);
}

#[kani::proof]
#[kani::unwind(2)]
fn smin_commutative_and_diagonal() {
    let a = any_grid(0.25);
    let b = any_grid(0.25);
    let k = any_smin_k();
    kani::assume(k > 0.0);

    let ab = smin(a, b, k);
    let ba = smin(b, a, k);
    let aa = smin(a, a, k);
    assert!((ab - ba).abs() <= 1e-4 && (aa - (a - 0.25 * k)).abs() <= 1e-4);
}

#[kani::proof]
#[kani::unwind(2)]
fn sd_sphere_bounds_and_symmetry() {
    let p = Vec3::new(
        any_small_coord(-4, 4, 0.25),
        any_small_coord(-4, 4, 0.25),
        any_small_coord(-4, 4, 0.25),
    );
    let r = any_pos_small(0, 8, 0.25);
    let d = sd_sphere(p, r);
    let neg = sd_sphere(Vec3::new(-p.x, -p.y, -p.z), r);
    assert!(
        d.is_finite() && d >= -r - 1e-5 && d == neg && sd_sphere(Vec3::new(0.0, 0.0, 0.0), r) == -r
    );
}
