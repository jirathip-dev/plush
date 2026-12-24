use crate::sdf::{Vec3, sd_capsule, sd_round_box};

use super::{any_pos_small, any_small_coord};

fn any_point() -> Vec3 {
    Vec3::new(
        any_small_coord(-4, 4, 0.25),
        any_small_coord(-4, 4, 0.25),
        any_small_coord(-4, 4, 0.25),
    )
}

fn any_round_box() -> (Vec3, f32, f32) {
    let h = Vec3::new(
        any_pos_small(1, 4, 0.25),
        any_pos_small(1, 4, 0.25),
        any_pos_small(1, 4, 0.25),
    );
    let min_h = h.x.min(h.y.min(h.z));
    let r = any_pos_small(0, 4, 0.25);
    kani::assume(r <= min_h);
    (h, min_h, r)
}

#[kani::proof]
#[kani::unwind(2)]
fn sd_round_box_bounds_and_center() {
    let p = any_point();
    let (h, min_h, r) = any_round_box();
    let d = sd_round_box(p, h, r);
    let center = sd_round_box(Vec3::new(0.0, 0.0, 0.0), h, r);
    assert!(d.is_finite() && d >= -min_h - 1e-5 && center == -min_h);
}

#[kani::proof]
#[kani::unwind(2)]
fn sd_round_box_mirror_symmetry() {
    let p = Vec3::new(
        any_small_coord(-2, 2, 0.5),
        any_small_coord(-2, 2, 0.5),
        any_small_coord(-2, 2, 0.5),
    );
    let (h, _, r) = any_round_box();
    let d = sd_round_box(p, h, r);
    assert!(
        sd_round_box(Vec3::new(-p.x, p.y, p.z), h, r) == d
            && sd_round_box(Vec3::new(p.x, -p.y, p.z), h, r) == d
            && sd_round_box(Vec3::new(p.x, p.y, -p.z), h, r) == d
    );
}

#[kani::proof]
#[kani::unwind(2)]
fn sd_capsule_endpoints_and_swap() {
    let p = any_point();
    let a = Vec3::new(0.0, 0.0, 0.0);
    let b = Vec3::new(0.0, any_pos_small(1, 8, 0.25), 0.0);
    let r = any_pos_small(0, 8, 0.25);

    let d = sd_capsule(p, a, b, r);
    let swapped = sd_capsule(p, b, a, r);
    assert!(
        d.is_finite()
            && d >= -r
            && (d - swapped).abs() <= 1e-4
            && sd_capsule(a, a, b, r) == -r
            && sd_capsule(b, a, b, r) == -r
    );
}
