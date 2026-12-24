use crate::body::math;
use crate::types::{PlushPrimitive, PrimitiveKind};
use core::ops::Sub;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    #[must_use]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    #[must_use]
    pub const fn from_array(v: [f32; 3]) -> Self {
        Self {
            x: v[0],
            y: v[1],
            z: v[2],
        }
    }

    #[must_use]
    pub fn mul_scalar(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }

    #[must_use]
    pub fn dot(self, rhs: Self) -> f32 {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }

    #[must_use]
    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }

    #[must_use]
    pub fn normalize(self) -> Self {
        let len = self.length().max(1e-6);
        self.mul_scalar(1.0 / len)
    }
}

impl From<Vec3> for [f32; 3] {
    fn from(v: Vec3) -> Self {
        [v.x, v.y, v.z]
    }
}

impl Sub for Vec3 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

#[must_use]
pub fn smin(a: f32, b: f32, k: f32) -> f32 {
    if k <= 0.0 {
        return a.min(b);
    }
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    mix(b, a, h) - k * h * (1.0 - h)
}

#[must_use]
fn mix(x: f32, y: f32, t: f32) -> f32 {
    x * (1.0 - t) + y * t
}

#[must_use]
pub fn sd_sphere(p: Vec3, radius: f32) -> f32 {
    p.length() - radius
}

#[must_use]
pub fn sd_ellipsoid(p: Vec3, radii: Vec3) -> f32 {
    math::ellipsoid(p.into(), radii.into())
}

#[must_use]
pub fn sd_round_box(p: Vec3, half_extents: Vec3, radius: f32) -> f32 {
    let q = Vec3::new(
        p.x.abs() - half_extents.x + radius,
        p.y.abs() - half_extents.y + radius,
        p.z.abs() - half_extents.z + radius,
    );
    let outside = Vec3::new(q.x.max(0.0), q.y.max(0.0), q.z.max(0.0)).length();
    let inside = q.x.max(q.y.max(q.z)).min(0.0);
    outside + inside - radius
}

#[must_use]
pub fn sd_capsule(point: Vec3, start: Vec3, end: Vec3, radius: f32) -> f32 {
    let pa = point - start;
    let ba = end - start;
    let factor = (pa.dot(ba) / ba.dot(ba).max(1e-5)).clamp(0.0, 1.0);
    (pa - ba.mul_scalar(factor)).length() - radius
}

#[must_use]
pub fn sd_round_cone(point: Vec3, start: Vec3, end: Vec3, r1: f32, r2: f32) -> f32 {
    math::round_cone(point.into(), start.into(), end.into(), r1, r2)
}

#[must_use]
pub fn sd_cylinder(p: Vec3, radius: f32, half_height: f32) -> f32 {
    let dx = p.x.hypot(p.z) - radius;
    let dy = p.y.abs() - half_height;
    dx.max(dy).min(0.0) + dx.max(0.0).hypot(dy.max(0.0))
}

#[must_use]
pub fn evaluate_primitive(primitive: &PlushPrimitive, p: Vec3) -> f32 {
    let vec = |opt: Option<[f32; 3]>| opt.map_or(Vec3::new(0.0, 0.0, 0.0), Vec3::from_array);
    match primitive.kind {
        PrimitiveKind::Sphere => sd_sphere(p - vec(primitive.center), primitive.r.unwrap_or(0.5)),
        PrimitiveKind::Ellipsoid => sd_ellipsoid(p - vec(primitive.center), vec(primitive.radii)),
        PrimitiveKind::RoundBox => sd_round_box(
            p - vec(primitive.center),
            vec(primitive.half_extents),
            primitive.r.unwrap_or(0.0),
        ),
        PrimitiveKind::Capsule => sd_capsule(
            p,
            vec(primitive.a),
            vec(primitive.b),
            primitive.r.unwrap_or(0.1),
        ),
        PrimitiveKind::RoundCone => sd_round_cone(
            p,
            vec(primitive.a),
            vec(primitive.b),
            primitive.r1.unwrap_or(0.1),
            primitive.r2.unwrap_or(0.1),
        ),
        PrimitiveKind::Cylinder => sd_cylinder(
            p - vec(primitive.center),
            primitive.r.unwrap_or(0.5),
            primitive.h.unwrap_or(0.5),
        ),
    }
}

#[must_use]
pub fn aces_film(x: f32) -> f32 {
    ((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14)).clamp(0.0, 1.0)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightingInput {
    pub normal: Vec3,
    pub light_dir: Vec3,
    pub view_dir: Vec3,
    pub albedo_linear: Vec3,
    pub key_color: Vec3,
    pub ambient_color: Vec3,
    pub rim_color: Vec3,
    pub wrap: f32,
    pub rim_strength: f32,
    pub fuzz: f32,
    pub ao: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightingResult {
    pub linear: Vec3,
    pub srgb: Vec3,
}

#[must_use]
pub fn evaluate_plush_lighting(input: &LightingInput) -> LightingResult {
    let n = input.normal.normalize();
    let l = input.light_dir.normalize();
    let v = input.view_dir.normalize();
    let wool = 0.93 + 0.12 * input.fuzz;
    let af = input.albedo_linear.mul_scalar(wool);
    let diff_key = ((n.dot(l) + input.wrap) / (1.0 + input.wrap)).clamp(0.0, 1.0);
    let hemi = 0.68 + 0.32 * n.y;
    let fresnel = (1.0 - n.dot(v).clamp(0.0, 1.0)).powf(2.5);

    let channel = |a_c: f32, k_c: f32, amb_c: f32, r_c: f32| -> f32 {
        a_c * (k_c * diff_key + amb_c * hemi) * input.ao
            + mix(a_c, r_c, 0.50) * fresnel * input.rim_strength * input.ao
    };

    let linear = Vec3::new(
        channel(
            af.x,
            input.key_color.x,
            input.ambient_color.x,
            input.rim_color.x,
        ),
        channel(
            af.y,
            input.key_color.y,
            input.ambient_color.y,
            input.rim_color.y,
        ),
        channel(
            af.z,
            input.key_color.z,
            input.ambient_color.z,
            input.rim_color.z,
        ),
    );
    let inv_gamma = 1.0 / 2.2;
    let srgb = Vec3::new(
        aces_film(linear.x).powf(inv_gamma),
        aces_film(linear.y).powf(inv_gamma),
        aces_film(linear.z).powf(inv_gamma),
    );
    LightingResult { linear, srgb }
}
