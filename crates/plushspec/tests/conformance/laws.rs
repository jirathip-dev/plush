use plushspec::{Frame, Vec3, sd_capsule, sd_round_box};

const SCALES: [f32; 4] = [0.5, 1.0, 2.0, 4.0];

fn grid(lo: i8, hi: i8, step: f32, stride: usize) -> Vec<f32> {
    (lo..=hi)
        .step_by(stride)
        .map(|n| f32::from(n) * step)
        .collect()
}

fn points(lo: i8, hi: i8, step: f32, stride: usize) -> Vec<[f32; 3]> {
    let g = grid(lo, hi, step, stride);
    let mut out = Vec::new();
    for &x in &g {
        for &y in &g {
            for &z in &g {
                out.push([x, y, z]);
            }
        }
    }
    out
}

fn frames(stride: usize) -> Vec<Frame> {
    let mut out = Vec::new();
    for origin in points(-8, 7, 0.25, stride) {
        for s in SCALES {
            out.push(Frame {
                s,
                ..Frame::t(origin)
            });
        }
    }
    out
}

fn close(a: [f32; 3], b: [f32; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() <= 1e-4)
}

fn round_boxes() -> Vec<(Vec3, f32, f32)> {
    let sizes = grid(1, 4, 0.25, 1);
    let mut out = Vec::new();
    for &x in &sizes {
        for &y in &sizes {
            for &z in &sizes {
                let min_h = x.min(y.min(z));
                for r in grid(0, 4, 0.25, 1).into_iter().filter(|r| *r <= min_h) {
                    out.push((Vec3::new(x, y, z), min_h, r));
                }
            }
        }
    }
    out
}

#[test]
fn l12_frame_scaled_inverse_on_a_sample() {
    for f in frames(5) {
        for p in points(-8, 7, 0.25, 3) {
            assert!(close(f.local(f.apply(p)), p), "{f:?} {p:?}");
            assert!(close(f.apply(f.local(p)), p), "{f:?} {p:?}");
        }
    }
}

#[test]
fn l13_frame_then_composes_on_a_sample() {
    let id = Frame::default();
    let fs = frames(7);
    for a in &fs {
        assert_eq!(id.then(a), *a);
        assert_eq!(a.then(&id), *a);
        for b in &fs {
            let ab = a.then(b);
            assert!((ab.s - a.s * b.s).abs() <= f32::EPSILON);
            for p in points(-4, 4, 0.25, 4) {
                assert!(close(ab.apply(p), a.apply(b.apply(p))), "{a:?} {b:?} {p:?}");
            }
        }
    }
}

#[test]
fn l14_round_box_bounds_and_center_on_the_grid() {
    let origin = Vec3::new(0.0, 0.0, 0.0);
    for (h, min_h, r) in round_boxes() {
        assert!((sd_round_box(origin, h, r) + min_h).abs() <= f32::EPSILON);
        for [x, y, z] in points(-4, 4, 0.25, 1) {
            let d = sd_round_box(Vec3::new(x, y, z), h, r);
            assert!(d.is_finite() && d >= -min_h - 1e-5, "{h:?} {r} {x} {y} {z}");
        }
    }
}

#[test]
fn l15_round_box_mirror_symmetry_on_the_grid() {
    for (h, _, r) in round_boxes() {
        for [x, y, z] in points(-2, 2, 0.5, 1) {
            let d = sd_round_box(Vec3::new(x, y, z), h, r);
            for m in [[-x, y, z], [x, -y, z], [x, y, -z]] {
                let dm = sd_round_box(Vec3::from_array(m), h, r);
                assert!((dm - d).abs() <= f32::EPSILON, "{h:?} {r} {m:?}");
            }
        }
    }
}

#[test]
fn l16_capsule_endpoints_and_swap_on_the_grid() {
    let a = Vec3::new(0.0, 0.0, 0.0);
    for len in grid(1, 8, 0.25, 1) {
        let b = Vec3::new(0.0, len, 0.0);
        for r in grid(0, 8, 0.25, 1) {
            assert!((sd_capsule(a, a, b, r) + r).abs() <= f32::EPSILON);
            assert!((sd_capsule(b, a, b, r) + r).abs() <= f32::EPSILON);
            for [x, y, z] in points(-4, 4, 0.25, 1) {
                let p = Vec3::new(x, y, z);
                let d = sd_capsule(p, a, b, r);
                assert!(d.is_finite() && d >= -r, "{len} {r} {x} {y} {z}");
                assert!(
                    (d - sd_capsule(p, b, a, r)).abs() <= 1e-4,
                    "{len} {r} {x} {y} {z}"
                );
            }
        }
    }
}
