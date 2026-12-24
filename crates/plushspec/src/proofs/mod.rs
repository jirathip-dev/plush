mod body_math;
mod dispatch;
mod frame;
mod frame_scale;
mod gait;
mod lighting;
mod noise;
mod plane;
mod schema;
mod sdf;
mod shading;
mod shapes;
mod solids;
mod value;

pub(super) fn any_finite(lo: f32, hi: f32) -> f32 {
    let v: f32 = kani::any();
    kani::assume(v.is_finite() && v >= lo && v <= hi);
    v
}

pub(super) fn any_grid(scale: f32) -> f32 {
    f32::from(kani::any::<i8>()) * scale
}

pub(super) fn any_small_coord(lo: i8, hi: i8, scale: f32) -> f32 {
    let n: i8 = kani::any();
    kani::assume(n >= lo && n <= hi);
    f32::from(n) * scale
}

pub(super) fn any_pos_small(lo: u8, hi: u8, scale: f32) -> f32 {
    let n: u8 = kani::any();
    kani::assume(n >= lo && n <= hi);
    f32::from(n) * scale
}

pub(super) fn any_v3_range(lo: i8, hi: i8, scale: f32) -> [f32; 3] {
    [
        any_small_coord(lo, hi, scale),
        any_small_coord(lo, hi, scale),
        any_small_coord(lo, hi, scale),
    ]
}
