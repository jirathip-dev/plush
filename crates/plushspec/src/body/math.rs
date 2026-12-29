pub(crate) type V3 = [f32; 3];
pub(crate) type V2 = [f32; 2];

pub(crate) fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub(crate) fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn scale(a: V3, s: f32) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

pub(crate) fn mul(a: V3, b: V3) -> V3 {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2]]
}

pub(crate) fn lerp(a: V3, b: V3, t: f32) -> V3 {
    add(a, scale(sub(b, a), t))
}

pub(crate) fn bounding_box(points: &[V3]) -> Option<[V3; 2]> {
    let (first, rest) = points.split_first()?;
    Some(rest.iter().fold([*first, *first], |[low, high], p| {
        [
            [low[0].min(p[0]), low[1].min(p[1]), low[2].min(p[2])],
            [high[0].max(p[0]), high[1].max(p[1]), high[2].max(p[2])],
        ]
    }))
}

pub(crate) fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn length(a: V3) -> f32 {
    dot(a, a).sqrt()
}

pub(crate) fn normalize(a: V3) -> V3 {
    let l = length(a);
    [a[0] / l, a[1] / l, a[2] / l]
}

pub(crate) fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(crate) fn dot2(a: V2, b: V2) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

pub(crate) fn len2(a: V2) -> f32 {
    dot2(a, a).sqrt()
}

pub(crate) fn same(a: f32, b: f32) -> bool {
    matches!(a.partial_cmp(&b), Some(core::cmp::Ordering::Equal))
}

pub(crate) fn mix(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t
}

pub(crate) fn clamp(x: f32, lo: f32, hi: f32) -> f32 {
    x.max(lo).min(hi)
}

pub(crate) fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = clamp((x - e0) / (e1 - e0), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub(crate) fn step(edge: f32, x: f32) -> f32 {
    if x < edge { 0.0 } else { 1.0 }
}

pub(crate) const UNDER_ONE: f32 = 0.999_999_94;

pub(crate) fn fract(x: f32) -> f32 {
    (x - x.floor()).min(UNDER_ONE)
}

pub(crate) fn sign(x: f32) -> f32 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        0.0
    }
}

pub(crate) fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = clamp(0.5 + 0.5 * (b - a) / k, 0.0, 1.0);
    mix(b, a, h) - k * h * (1.0 - h)
}

pub(crate) fn ellipsoid(p: V3, r: V3) -> f32 {
    let k0 = length([p[0] / r[0], p[1] / r[1], p[2] / r[2]]);
    let k1 = length([
        p[0] / (r[0] * r[0]),
        p[1] / (r[1] * r[1]),
        p[2] / (r[2] * r[2]),
    ]);
    k0 * (k0 - 1.0) / k1.max(1e-5)
}

pub(crate) fn round_cone(p: V3, a: V3, b: V3, r1: f32, r2: f32) -> f32 {
    let ba = sub(b, a);
    let l2 = dot(ba, ba);
    let rr = r1 - r2;
    let a2 = l2 - rr * rr;
    let il2 = 1.0 / l2.max(1e-5);
    let pa = sub(p, a);
    let along = dot(pa, ba);
    let past = along - l2;
    let perp = sub(scale(pa, l2), scale(ba, along));
    let x2 = dot(perp, perp);
    let y2 = along * along * l2;
    let z2 = past * past * l2;
    let bound = sign(rr) * rr * rr * x2;
    if sign(past) * a2 * z2 > bound {
        return (x2 + z2).sqrt() * il2 - r2;
    }
    if sign(along) * a2 * y2 < bound {
        return (x2 + y2).sqrt() * il2 - r1;
    }
    ((x2 * a2 * il2).sqrt() + along * rr) * il2 - r1
}

pub(crate) fn torus(p: V3, big: f32, r: f32) -> f32 {
    len2([len2([p[0], p[2]]) - big, p[1]]) - r
}

pub(crate) fn heart(v: V2) -> f32 {
    let p = [v[0].abs(), v[1]];
    if p[1] + p[0] > 1.0 {
        let q = [p[0] - 0.25, p[1] - 0.75];
        return dot2(q, q).sqrt() - 2.0_f32.sqrt() / 4.0;
    }
    let q1 = [p[0], p[1] - 1.0];
    let m = 0.5 * (p[0] + p[1]).max(0.0);
    let q2 = [p[0] - m, p[1] - m];
    dot2(q1, q1).min(dot2(q2, q2)).sqrt() * sign(p[0] - p[1])
}

pub(crate) fn segment(p: V2, a: V2, b: V2) -> f32 {
    let pa = [p[0] - a[0], p[1] - a[1]];
    let ba = [b[0] - a[0], b[1] - a[1]];
    let h = clamp(dot2(pa, ba) / dot2(ba, ba).max(1e-5), 0.0, 1.0);
    len2([pa[0] - ba[0] * h, pa[1] - ba[1] * h])
}

#[cfg(test)]
#[path = "math_tests.rs"]
mod tests;
