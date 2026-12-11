use crate::sdf::{Vec3, aces_film};

use super::{any_grid, any_small_coord};

#[kani::proof]
#[kani::unwind(2)]
fn normalize_finite_and_unit_bound() {
    let v = Vec3::new(
        any_small_coord(-4, 4, 0.25),
        any_small_coord(-4, 4, 0.25),
        any_small_coord(-4, 4, 0.25),
    );
    let n = v.normalize();
    let finite = n.x.is_finite() && n.y.is_finite() && n.z.is_finite();
    let bounded = n.x.abs() <= 1.0 + 1e-5 && n.y.abs() <= 1.0 + 1e-5 && n.z.abs() <= 1.0 + 1e-5;
    let unit = if v.dot(v) == 0.0 {
        n == Vec3::new(0.0, 0.0, 0.0)
    } else {
        (n.dot(n) - 1.0).abs() <= 1e-3
    };
    assert!(finite && bounded && unit);
}

#[kani::proof]
#[kani::unwind(2)]
fn aces_film_clamped_unit_interval() {
    let x = any_grid(0.25);
    let y = aces_film(x);
    let x1 = f32::from(kani::any::<u8>()) * 0.125;
    let x2 = f32::from(kani::any::<u8>()) * 0.125;
    let mono = x1 > x2 || aces_film(x1) <= aces_film(x2) + 1e-5;
    assert!(y.is_finite() && y >= 0.0 && y <= 1.0 && aces_film(0.0) == 0.0 && mono);
}
