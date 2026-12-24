use crate::sdf::{
    Vec3, evaluate_primitive, sd_capsule, sd_cylinder, sd_ellipsoid, sd_round_box, sd_round_cone,
    sd_sphere,
};
use crate::types::{PlushPrimitive, PrimitiveKind};

use super::any_v3_range;

fn tag(v: Vec3, turn: u32) -> u32 {
    v.x.to_bits().rotate_left(turn)
        ^ v.y.to_bits().rotate_left(turn + 3)
        ^ v.z.to_bits().rotate_left(turn + 6)
}

fn sphere_tag(p: Vec3, r: f32) -> f32 {
    f32::from_bits(tag(p, 0) ^ r.to_bits() ^ 1)
}

fn ellipsoid_tag(p: Vec3, radii: Vec3) -> f32 {
    f32::from_bits(tag(p, 0) ^ tag(radii, 9) ^ 2)
}

fn round_box_tag(p: Vec3, half: Vec3, r: f32) -> f32 {
    f32::from_bits(tag(p, 0) ^ tag(half, 9) ^ r.to_bits() ^ 3)
}

fn capsule_tag(p: Vec3, a: Vec3, b: Vec3, r: f32) -> f32 {
    f32::from_bits(tag(p, 0) ^ tag(a, 9) ^ tag(b, 18) ^ r.to_bits() ^ 4)
}

fn round_cone_tag(p: Vec3, a: Vec3, b: Vec3, r1: f32, r2: f32) -> f32 {
    let radii = r1.to_bits() ^ r2.to_bits().rotate_left(5);
    f32::from_bits(tag(p, 0) ^ tag(a, 9) ^ tag(b, 18) ^ radii ^ 5)
}

fn cylinder_tag(p: Vec3, r: f32, h: f32) -> f32 {
    f32::from_bits(tag(p, 0) ^ r.to_bits() ^ h.to_bits().rotate_left(5) ^ 6)
}

fn any_kind() -> PrimitiveKind {
    let k: u8 = kani::any();
    match k {
        0 => PrimitiveKind::Sphere,
        1 => PrimitiveKind::Ellipsoid,
        2 => PrimitiveKind::RoundBox,
        3 => PrimitiveKind::Capsule,
        4 => PrimitiveKind::RoundCone,
        _ => PrimitiveKind::Cylinder,
    }
}

#[kani::proof]
#[kani::unwind(2)]
#[kani::stub(sd_sphere, sphere_tag)]
#[kani::stub(sd_ellipsoid, ellipsoid_tag)]
#[kani::stub(sd_round_box, round_box_tag)]
#[kani::stub(sd_capsule, capsule_tag)]
#[kani::stub(sd_round_cone, round_cone_tag)]
#[kani::stub(sd_cylinder, cylinder_tag)]
fn evaluate_primitive_is_its_kernel() {
    let kind = any_kind();
    let center = [0.5, -0.5, 1.0];
    let radii = [1.0, 0.5, 0.25];
    let half = [0.5, 1.0, 2.0];
    let start = [-0.5, 0.0, 0.5];
    let end = [0.5, 1.0, -0.5];
    let [r, r1, r2, h] = [0.25, 0.5, 0.125, 0.75];
    let prim = PlushPrimitive {
        id: String::new(),
        kind,
        center: Some(center),
        radii: Some(radii),
        half_extents: Some(half),
        a: Some(start),
        b: Some(end),
        r: Some(r),
        r1: Some(r1),
        r2: Some(r2),
        h: Some(h),
        smin_k: 0.0,
        material: String::new(),
    };
    let p = Vec3::from_array(any_v3_range(-4, 4, 0.25));
    let (a, b) = (Vec3::from_array(start), Vec3::from_array(end));
    let q = p - Vec3::from_array(center);
    let want = match kind {
        PrimitiveKind::Sphere => sphere_tag(q, r),
        PrimitiveKind::Ellipsoid => ellipsoid_tag(q, Vec3::from_array(radii)),
        PrimitiveKind::RoundBox => round_box_tag(q, Vec3::from_array(half), r),
        PrimitiveKind::Capsule => capsule_tag(p, a, b, r),
        PrimitiveKind::RoundCone => round_cone_tag(p, a, b, r1, r2),
        PrimitiveKind::Cylinder => cylinder_tag(q, r, h),
    };
    assert!(evaluate_primitive(&prim, p).to_bits() == want.to_bits());
}
