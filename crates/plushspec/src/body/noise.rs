use super::math::{
    V3, add, cross, dot, ellipsoid, fract, len2, mix, normalize, scale, segment, smoothstep, sub,
};

const OFFSETS: [f32; 3] = [-1.0, 0.0, 1.0];
const INV_PI_LITERAL: f32 = f32::from_bits(0x3ea2_f984);

fn same(a: f32, b: f32) -> bool {
    matches!(a.partial_cmp(&b), Some(core::cmp::Ordering::Equal))
}

/// MATH §7: a hash of a point to `[0, 1)`.
#[must_use]
pub fn hash1(p: V3) -> f32 {
    let q = p.map(|c| fract(c * INV_PI_LITERAL + 0.1) * 17.0);
    fract(q[0] * q[1] * q[2] * (q[0] + q[1] + q[2]))
}

/// MATH §7: a hash of a point to three values in `[0, 1)`.
#[must_use]
pub fn hash3(p: V3) -> V3 {
    let q = [
        dot(p, [127.1, 311.7, 74.7]),
        dot(p, [269.5, 183.3, 246.1]),
        dot(p, [113.5, 271.9, 124.6]),
    ];
    q.map(|c| fract(c.sin() * 43_758.547))
}

/// MATH §7: trilinear value noise.
#[must_use]
pub fn vnoise(x: V3) -> f32 {
    let i = x.map(f32::floor);
    let f = x.map(fract).map(|c| c * c * (3.0 - 2.0 * c));
    let h = |dx: f32, dy: f32, dz: f32| hash1(add(i, [dx, dy, dz]));
    mix(
        mix(
            mix(h(0.0, 0.0, 0.0), h(1.0, 0.0, 0.0), f[0]),
            mix(h(0.0, 1.0, 0.0), h(1.0, 1.0, 0.0), f[0]),
            f[1],
        ),
        mix(
            mix(h(0.0, 0.0, 1.0), h(1.0, 0.0, 1.0), f[0]),
            mix(h(0.0, 1.0, 1.0), h(1.0, 1.0, 1.0), f[0]),
            f[1],
        ),
        f[2],
    )
}

/// MATH §7: distance to the nearest jittered cell point.
#[must_use]
pub fn worley(point: V3) -> f32 {
    let cell = point.map(f32::floor);
    let frac = point.map(fract);
    let mut best: f32 = 8.0;
    for dz in OFFSETS {
        for dy in OFFSETS {
            for dx in OFFSETS {
                let offset = [dx, dy, dz];
                let jitter = scale(hash3(add(cell, offset)), 0.8);
                let delta = sub(add(add(offset, jitter), [0.1; 3]), frac);
                best = best.min(dot(delta, delta));
            }
        }
    }
    best.sqrt()
}

/// MATH §7: the fleece pile height.
#[must_use]
pub fn sherpa(p: V3, clump: bool) -> f32 {
    let a = worley(scale(p, 27.0));
    let b = worley(add(scale(p, 43.0), [7.1; 3]));
    if clump {
        return 0.8 * smoothstep(0.95, 0.05, a) * (0.85 + 0.15 * smoothstep(0.9, 0.2, b));
    }
    let lp = 1.0 - smoothstep(0.0, 0.13, (a - 0.36).abs());
    0.55 * smoothstep(0.78, 0.12, a) + 0.25 * lp + 0.3 * smoothstep(0.7, 0.1, b)
}

/// MATH §7: a bead eye in the pose's eye kind with the blink.
#[must_use]
pub fn bead_eye(q: V3, n: V3, s: f32, r: f32, kind: f32, blink: f32) -> f32 {
    let tx = scale(normalize(cross([0.0, 1.0, 0.0], n)), s);
    let ty = scale(cross(n, tx), s);
    let local = [dot(q, tx), dot(q, ty), dot(q, n)];
    if same(kind, 0.0) || same(kind, 3.0) {
        return ellipsoid(local, [r, r * mix(1.0, 0.16, blink), r]);
    }
    if same(kind, 1.0) {
        return ellipsoid(local, [r, r * 0.16, r]);
    }
    if same(kind, 2.0) {
        return ellipsoid(local, [r, r * mix(0.45, 0.16, blink), r]);
    }
    if same(kind, 6.0) {
        let lid = ellipsoid(sub(local, [0.0, -0.15 * r, 0.0]), [r * 1.12, r * 0.9, r]);
        return lid.max(local[1] + 0.05 * r);
    }
    let mut arc = [local[0] / r, local[1] / r];
    let d2 = if same(kind, 4.0) {
        arc[1] += 0.7 * arc[0] * arc[0];
        segment(arc, [-1.05, -0.25], [1.05, -0.25])
    } else {
        arc[1] = arc[1].abs();
        segment(arc, [1.0, 0.62], [-0.95, 0.0])
    };
    let edge = [(d2 - 0.2) * r, local[2].abs() - r * 0.55];
    edge[0].max(edge[1]).min(0.0) + len2([edge[0].max(0.0), edge[1].max(0.0)])
}

/// MATH §7: an eye's facing for side `s`, turned by the look offset.
#[must_use]
pub fn eye_dir(s: f32, base: V3, gain: [f32; 2], look: [f32; 2]) -> V3 {
    let d = normalize([s * base[0], base[1], base[2]]);
    normalize(add(d, [look[0] * gain[0], look[1] * gain[1], 0.0]))
}
