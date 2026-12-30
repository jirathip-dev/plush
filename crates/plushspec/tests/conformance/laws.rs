use plushspec::Frame;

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
