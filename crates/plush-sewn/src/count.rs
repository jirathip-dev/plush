use loom_render::Vec3;
use plushspec::cycle_fraction;

pub(crate) fn slot(index: u32) -> usize {
    usize::try_from(index).unwrap_or(usize::MAX)
}

pub(crate) fn index(slot: usize) -> u32 {
    u32::try_from(slot).unwrap_or(u32::MAX)
}

pub(crate) fn float(count: usize) -> f32 {
    f32::from(u16::try_from(count).unwrap_or(u16::MAX))
}

pub(crate) fn whole(value: f32, most: usize) -> usize {
    let (mut low, mut high) = (0, most.min(usize::from(u16::MAX)));
    while low < high {
        let mid = (low + high).div_ceil(2);
        if float(mid) <= value {
            low = mid;
        } else {
            high = mid - 1;
        }
    }
    low
}

pub(crate) fn step(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub(crate) fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub(crate) fn finite(value: f32, other: f32) -> f32 {
    if value.is_finite() { value } else { other }
}

pub(crate) fn unit(value: f32) -> f32 {
    finite(value, 0.0).clamp(0.0, 1.0)
}

pub(crate) fn place(at: Vec3) -> Vec3 {
    if at.is_finite() { at } else { Vec3::ZERO }
}

pub(crate) fn blend(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    Vec3::from(a).lerp(Vec3::from(b), t).to_array()
}

pub(crate) fn turned(turns: f32) -> f32 {
    cycle_fraction(turns, 1.0)
}

pub(crate) fn mirrored(p: Vec3) -> Vec3 {
    p.with_x(-p.x)
}

pub(crate) fn sided(p: Vec3, right: bool) -> Vec3 {
    if right { p } else { mirrored(p) }
}

pub(crate) fn chance(x: i32, y: i32, z: i32) -> f32 {
    let part = |v: i32, by: u32| u32::from_ne_bytes(v.to_ne_bytes()).wrapping_mul(by);
    let mut mixed = part(x, 0x9E37_79B1) ^ part(y, 0x85EB_CA6B) ^ part(z, 0xC2B2_AE35);
    mixed = (mixed ^ (mixed >> 15)).wrapping_mul(0x2C1B_3C6D);
    mixed = (mixed ^ (mixed >> 12)).wrapping_mul(0x297A_2D39);
    let [_, _, high, low] = (mixed ^ (mixed >> 15)).to_be_bytes();
    f32::from(u16::from_be_bytes([high, low])) / 65_536.0
}

pub(crate) fn cell(value: f32) -> i32 {
    let most = 30_000;
    let up = whole(value.abs(), most);
    let near = i32::try_from(up).unwrap_or(0);
    if value >= 0.0 {
        near
    } else if float(up) < -value {
        -near - 1
    } else {
        -near
    }
}

pub(crate) fn noise(p: Vec3) -> f32 {
    let base = p.floor();
    let off = p - base;
    let off = off * off * (Vec3::splat(3.0) - 2.0 * off);
    let [x, y, z] = base.to_array().map(cell);
    let at = |i, j, k| chance(x + i, y + j, z + k);
    let row = |j, k| mix(at(0, j, k), at(1, j, k), off.x);
    let face = |k| mix(row(0, k), row(1, k), off.y);
    mix(face(0), face(1), off.z)
}

#[cfg(test)]
pub(crate) mod tests;
