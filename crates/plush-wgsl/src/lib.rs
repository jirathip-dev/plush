mod emit;
mod props;
mod rig;
mod shader;

pub use props::{PLACED_BYTES, PropMissing, placed_bytes, props_shader};
pub use rig::{RIG_BYTES, rig_bytes};
pub use shader::{Shader, shader};

/// Append to the body shader for optional rest-space fleece shading.
pub const FLEECE_WGSL: &str = include_str!("fleece.wgsl");

/// Cap physical pixels by longest edge, skipping zero-sized surfaces or budgets.
#[must_use]
pub fn drawable_size(pixels: [u32; 2], budget: u32) -> Option<[u32; 2]> {
    let [w, h] = pixels;
    let longest = w.max(h);
    if w.min(h) == 0 || budget == 0 {
        return None;
    }
    let divisor = u64::from(longest);
    let limit = u64::from(budget.min(longest));
    Some(pixels.map(|side| {
        let rounded = (u64::from(side) * limit + divisor / 2) / divisor;
        u32::try_from(rounded.max(1)).unwrap_or(budget)
    }))
}
