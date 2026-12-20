use crate::rig::{Frame, PlushRigPose, blend};

use super::any_v3_range;

#[kani::proof]
#[kani::unwind(4)]
fn frame_translation_inverse() {
    let p = any_v3_range(-8, 7, 0.25);
    let f = Frame::t(any_v3_range(-8, 7, 0.25));
    let rt = f.local(f.apply(p));
    assert!(
        (rt[0] - p[0]).abs() <= 1e-4
            && (rt[1] - p[1]).abs() <= 1e-4
            && (rt[2] - p[2]).abs() <= 1e-4
    );
}

#[kani::proof]
#[kani::unwind(4)]
fn pose_blend_bounds_and_flags() {
    let mut a = PlushRigPose::default();
    let mut b = PlushRigPose::default();
    a.view = f32::from(kani::any::<i8>());
    b.view = f32::from(kani::any::<i8>());
    a.lean = f32::from(kani::any::<i8>());
    b.lean = f32::from(kani::any::<i8>());
    a.tongue.0 = kani::any();
    b.tongue.0 = kani::any();
    a.lie.0 = kani::any();
    b.lie.0 = kani::any();

    let t_step: u8 = kani::any();
    kani::assume(t_step <= 8);
    let t = f32::from(t_step) * 0.125;

    let out = blend(&a, &b, t);
    let flags_ok = if t < 0.5 {
        out.tongue == a.tongue && out.lie == a.lie
    } else {
        out.tongue == b.tongue && out.lie == b.lie
    };
    let view_ok = out.view.is_finite()
        && out.view >= a.view.min(b.view) - 1e-4
        && out.view <= a.view.max(b.view) + 1e-4;
    let lean_ok = out.lean.is_finite()
        && out.lean >= a.lean.min(b.lean) - 1e-4
        && out.lean <= a.lean.max(b.lean) + 1e-4;
    let end_ok = (t_step != 0 || (out.view == a.view && out.lean == a.lean))
        && (t_step != 8 || (out.view == b.view && out.lean == b.lean));
    assert!(flags_ok && view_ok && lean_ok && end_ok);
}
