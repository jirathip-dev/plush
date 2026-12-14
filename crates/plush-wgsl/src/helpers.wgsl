struct PlushRig {
    to_figure: mat4x4<f32>,
    hips: mat4x4<f32>,
    head: mat4x4<f32>,
    leg: array<mat4x4<f32>, 2>,
    shin: array<mat4x4<f32>, 2>,
    shoe: array<mat4x4<f32>, 2>,
    arm_root: array<vec4<f32>, 2>,
    elbow: array<vec4<f32>, 2>,
    paw: array<vec4<f32>, 2>,
    tail: array<vec4<f32>, 4>,
    palette: array<vec4<f32>, 10>,
    channels: array<vec4<f32>, 4>,
    poke_at: vec4<f32>,
    look: vec4<f32>,
    bound: vec4<f32>,
    scale: vec4<f32>,
}

fn plush_fract(x: f32) -> f32 {
    return min(x - floor(x), 0.99999994);
}

fn plush_fract2(x: vec2<f32>) -> vec2<f32> {
    return min(x - floor(x), vec2<f32>(0.99999994));
}

fn plush_fract3(x: vec3<f32>) -> vec3<f32> {
    return min(x - floor(x), vec3<f32>(0.99999994));
}

fn plush_smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = clamp((x - e0) / (e1 - e0), 0.0, 1.0);
    return t * t * (3.0 - 2.0 * t);
}

fn plush_smoothstep2(e0: vec2<f32>, e1: vec2<f32>, x: vec2<f32>) -> vec2<f32> {
    let t = clamp((x - e0) / (e1 - e0), vec2<f32>(0.0), vec2<f32>(1.0));
    return t * t * (3.0 - 2.0 * t);
}

fn plush_smoothstep3(e0: vec3<f32>, e1: vec3<f32>, x: vec3<f32>) -> vec3<f32> {
    let t = clamp((x - e0) / (e1 - e0), vec3<f32>(0.0), vec3<f32>(1.0));
    return t * t * (3.0 - 2.0 * t);
}

fn plush_smin(a: f32, b: f32, k: f32) -> f32 {
    let h = clamp(0.5 + 0.5 * (b - a) / k, 0.0, 1.0);
    return mix(b, a, h) - k * h * (1.0 - h);
}

fn plush_ellipsoid(p: vec3<f32>, r: vec3<f32>) -> f32 {
    let k0 = length(p / r);
    let k1 = length(p / (r * r));
    return k0 * (k0 - 1.0) / max(k1, 1e-5);
}

fn plush_round_cone(p: vec3<f32>, a: vec3<f32>, b: vec3<f32>, r1: f32, r2: f32) -> f32 {
    let ba = b - a;
    let l2 = dot(ba, ba);
    let rr = r1 - r2;
    let a2 = l2 - rr * rr;
    let il2 = 1.0 / max(l2, 1e-5);
    let pa = p - a;
    let along = dot(pa, ba);
    let past = along - l2;
    let perp = pa * l2 - ba * along;
    let x2 = dot(perp, perp);
    let y2 = along * along * l2;
    let z2 = past * past * l2;
    let bound = sign(rr) * rr * rr * x2;
    if (sign(past) * a2 * z2 > bound) {
        return sqrt(x2 + z2) * il2 - r2;
    }
    if (sign(along) * a2 * y2 < bound) {
        return sqrt(x2 + y2) * il2 - r1;
    }
    return (sqrt(x2 * a2 * il2) + along * rr) * il2 - r1;
}

fn plush_torus(p: vec3<f32>, big: f32, r: f32) -> f32 {
    return length(vec2<f32>(length(p.xz) - big, p.y)) - r;
}

fn plush_heart(v: vec2<f32>) -> f32 {
    let p = vec2<f32>(abs(v.x), v.y);
    if (p.y + p.x > 1.0) {
        let q = p - vec2<f32>(0.25, 0.75);
        return sqrt(dot(q, q)) - sqrt(2.0) / 4.0;
    }
    let q1 = p - vec2<f32>(0.0, 1.0);
    let q2 = p - vec2<f32>(0.5 * max(p.x + p.y, 0.0));
    return sqrt(min(dot(q1, q1), dot(q2, q2))) * sign(p.x - p.y);
}

fn plush_segment(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-5), 0.0, 1.0);
    return length(pa - ba * h);
}

fn plush_hash1(p: vec3<f32>) -> f32 {
    let q = plush_fract3(p * 0.3183099 + 0.1) * 17.0;
    return plush_fract(q.x * q.y * q.z * (q.x + q.y + q.z));
}

fn plush_hash3(p: vec3<f32>) -> vec3<f32> {
    let q = vec3<f32>(
        dot(p, vec3<f32>(127.1, 311.7, 74.7)),
        dot(p, vec3<f32>(269.5, 183.3, 246.1)),
        dot(p, vec3<f32>(113.5, 271.9, 124.6)),
    );
    return plush_fract3(sin(q) * 43758.547);
}

fn plush_vnoise(x: vec3<f32>) -> f32 {
    let i = floor(x);
    let g = plush_fract3(x);
    let f = g * g * (3.0 - 2.0 * g);
    return mix(
        mix(
            mix(plush_hash1(i), plush_hash1(i + vec3<f32>(1.0, 0.0, 0.0)), f.x),
            mix(plush_hash1(i + vec3<f32>(0.0, 1.0, 0.0)), plush_hash1(i + vec3<f32>(1.0, 1.0, 0.0)), f.x),
            f.y,
        ),
        mix(
            mix(plush_hash1(i + vec3<f32>(0.0, 0.0, 1.0)), plush_hash1(i + vec3<f32>(1.0, 0.0, 1.0)), f.x),
            mix(plush_hash1(i + vec3<f32>(0.0, 1.0, 1.0)), plush_hash1(i + vec3<f32>(1.0, 1.0, 1.0)), f.x),
            f.y,
        ),
        f.z,
    );
}

fn plush_worley(point: vec3<f32>) -> f32 {
    let cell = floor(point);
    let frac = plush_fract3(point);
    var best = 8.0;
    for (var dz = -1; dz <= 1; dz++) {
        for (var dy = -1; dy <= 1; dy++) {
            for (var dx = -1; dx <= 1; dx++) {
                let offset = vec3<f32>(f32(dx), f32(dy), f32(dz));
                let jitter = plush_hash3(cell + offset) * 0.8;
                let delta = offset + jitter + vec3<f32>(0.1) - frac;
                best = min(best, dot(delta, delta));
            }
        }
    }
    return sqrt(best);
}

fn plush_sherpa(p: vec3<f32>, clump: bool) -> f32 {
    let a = plush_worley(p * 27.0);
    let b = plush_worley(p * 43.0 + vec3<f32>(7.1));
    if (clump) {
        return 0.8 * plush_smoothstep(0.95, 0.05, a) * (0.85 + 0.15 * plush_smoothstep(0.9, 0.2, b));
    }
    let lp = 1.0 - plush_smoothstep(0.0, 0.13, abs(a - 0.36));
    return 0.55 * plush_smoothstep(0.78, 0.12, a) + 0.25 * lp + 0.3 * plush_smoothstep(0.7, 0.1, b);
}

fn plush_bead_eye(q: vec3<f32>, n: vec3<f32>, s: f32, r: f32, kind: f32, blink: f32) -> f32 {
    let tx = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), n)) * s;
    let ty = cross(n, tx) * s;
    let local = vec3<f32>(dot(q, tx), dot(q, ty), dot(q, n));
    if (kind == 0.0 || kind == 3.0) {
        return plush_ellipsoid(local, vec3<f32>(r, r * mix(1.0, 0.16, blink), r));
    }
    if (kind == 1.0) {
        return plush_ellipsoid(local, vec3<f32>(r, r * 0.16, r));
    }
    if (kind == 2.0) {
        return plush_ellipsoid(local, vec3<f32>(r, r * mix(0.45, 0.16, blink), r));
    }
    if (kind == 6.0) {
        let lid = plush_ellipsoid(local - vec3<f32>(0.0, -0.15 * r, 0.0), vec3<f32>(r * 1.12, r * 0.9, r));
        return max(lid, local.y + 0.05 * r);
    }
    var arc = local.xy / r;
    var d2: f32;
    if (kind == 4.0) {
        arc.y += 0.7 * arc.x * arc.x;
        d2 = plush_segment(arc, vec2<f32>(-1.05, -0.25), vec2<f32>(1.05, -0.25));
    } else {
        arc.y = abs(arc.y);
        d2 = plush_segment(arc, vec2<f32>(1.0, 0.62), vec2<f32>(-0.95, 0.0));
    }
    let edge = vec2<f32>((d2 - 0.2) * r, abs(local.z) - r * 0.55);
    return min(max(edge.x, edge.y), 0.0) + length(max(edge, vec2<f32>(0.0)));
}

fn plush_eye_dir(s: f32, base: vec3<f32>, gain: vec2<f32>, look: vec2<f32>) -> vec3<f32> {
    let d = normalize(base * vec3<f32>(s, 1.0, 1.0));
    return normalize(d + vec3<f32>(look.x * gain.x, look.y * gain.y, 0.0));
}
