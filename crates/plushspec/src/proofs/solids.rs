use crate::sdf::{Vec3, sd_cylinder, sd_ellipsoid, sd_round_cone};

use super::any_v3_range;

const ORIGIN: Vec3 = Vec3::new(0.0, 0.0, 0.0);

fn any_point() -> Vec3 {
    Vec3::from_array(any_v3_range(-2, 2, 0.5))
}

fn opposite(p: Vec3) -> Vec3 {
    Vec3::new(-p.x, -p.y, -p.z)
}

fn root_of_squares(x: f32, y: f32) -> f32 {
    (x * x + y * y).sqrt()
}

#[kani::proof]
#[kani::unwind(2)]
#[kani::solver(kissat)]
fn sd_ellipsoid_side_and_symmetry() {
    let p = any_point();
    let radii = Vec3::new(1.0, 0.5, 0.25);
    let d = sd_ellipsoid(p, radii);
    let q = Vec3::new(p.x / radii.x, p.y / radii.y, p.z / radii.z);
    assert!(
        d.is_finite()
            && (d > 0.0) == (q.dot(q) > 1.0)
            && sd_ellipsoid(opposite(p), radii) == d
            && sd_ellipsoid(ORIGIN, radii) == 0.0
    );
}

fn round_cone_holds(p: Vec3, len: f32, r1: f32, r2: f32) -> bool {
    let b = Vec3::new(0.0, len, 0.0);
    let d = sd_round_cone(p, ORIGIN, b, r1, r2);
    d.is_finite()
        && d >= -r1.max(r2) - 1e-5
        && sd_round_cone(ORIGIN, ORIGIN, b, r1, r2) == -r1
        && (sd_round_cone(b, ORIGIN, b, r1, r2) + r2).abs() <= 1e-5
}

#[kani::proof]
#[kani::unwind(2)]
fn sd_round_cone_ends_and_bound() {
    let p = any_point();
    let case: u8 = kani::any();
    assert!(match case {
        0 => round_cone_holds(p, 1.0, 0.5, 0.25),
        1 => round_cone_holds(p, 1.0, 0.25, 0.5),
        _ => round_cone_holds(p, 2.0, 0.5, 0.5),
    });
}

fn cylinder_holds(p: Vec3, r: f32, h: f32) -> bool {
    let d = sd_cylinder(p, r, h);
    let deepest = -r.min(h);
    d.is_finite()
        && d >= deepest
        && sd_cylinder(opposite(p), r, h) == d
        && sd_cylinder(ORIGIN, r, h) == deepest
}

#[kani::proof]
#[kani::unwind(2)]
#[kani::solver(kissat)]
#[kani::stub(f32::hypot, root_of_squares)]
fn sd_cylinder_bound_center_and_symmetry() {
    let p = any_point();
    assert!(if kani::any() {
        cylinder_holds(p, 0.5, 1.0)
    } else {
        cylinder_holds(p, 1.0, 0.25)
    });
}
