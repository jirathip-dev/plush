use crate::rig::Frame;

use super::{any_small_coord, any_v3_range};

fn any_pow2_scale() -> f32 {
    let idx: u8 = kani::any();
    kani::assume(idx < 4);
    match idx {
        0 => 0.5,
        1 => 1.0,
        2 => 2.0,
        _ => 4.0,
    }
}

fn scaled_frame() -> Frame {
    Frame {
        s: any_pow2_scale(),
        ..Frame::t(any_v3_range(-8, 7, 0.25))
    }
}

fn close(a: [f32; 3], b: [f32; 3]) -> bool {
    (a[0] - b[0]).abs() <= 1e-4 && (a[1] - b[1]).abs() <= 1e-4 && (a[2] - b[2]).abs() <= 1e-4
}

#[kani::proof]
#[kani::unwind(4)]
fn frame_scaled_inverse() {
    let p = any_v3_range(-8, 7, 0.25);
    let f = scaled_frame();
    assert!(close(f.local(f.apply(p)), p) && close(f.apply(f.local(p)), p));
}

#[kani::proof]
#[kani::unwind(4)]
fn frame_then_composes_apply() {
    let p = [
        any_small_coord(-4, 4, 0.25),
        any_small_coord(-4, 4, 0.25),
        any_small_coord(-4, 4, 0.25),
    ];
    let a = scaled_frame();
    let b = scaled_frame();
    let ab = a.then(&b);
    let id = Frame::default();
    assert!(
        close(ab.apply(p), a.apply(b.apply(p)))
            && ab.s == a.s * b.s
            && id.then(&a) == a
            && a.then(&id) == a
    );
}
