use plushspec::body::typing::{BodyType, CHANNELS};
use plushspec::{BodyChannels, Frame, Placement, Plush, PlushRigSkeleton};

/// The length of `PlushRig`: nine matrices and twenty-eight `vec4`s.
pub const RIG_BYTES: usize = 1024;

const MARGIN: f32 = 0.35;
const SQUASH_LIMIT: f32 = 0.25;

/// The bytes of `PlushRig` for a plush in a posed skeleton, with its channels, where it stands.
#[must_use]
pub fn rig_bytes(
    plush: &Plush,
    skeleton: &PlushRigSkeleton,
    channels: &BodyChannels,
    place: &Placement,
) -> [u8; RIG_BYTES] {
    let q = place.squash.clamp(-SQUASH_LIMIT, SQUASH_LIMIT);
    let wide = 1.0 + q * 0.5;
    let tall = 1.0 - q;
    let world = place.world;
    let mut floats = affine(|p| {
        let local = world.local(p);
        [local[0] / wide, local[1] / tall, local[2] / wide]
    });
    let bones = [&skeleton.hips, &skeleton.head]
        .into_iter()
        .chain(&skeleton.leg)
        .chain(&skeleton.shin)
        .chain(&skeleton.shoe);
    floats.extend(bones.flat_map(|b| affine(|p| b.local(p))));
    let elbow = skeleton.elbow();
    let points = skeleton.arm_root.iter().chain(&elbow);
    floats.extend(points.chain(&skeleton.paw).flat_map(|p| padded(*p)));
    floats.extend(skeleton.tail.iter().flatten());
    let palette = plush.spec().palette.named();
    floats.extend(palette.iter().flat_map(|(_, c)| padded(*c)));
    let scalars = CHANNELS.iter().filter(|(_, t)| *t == BodyType::Float);
    floats.extend(scalars.map(|(n, _)| channels.floats.get(*n).copied().unwrap_or(0.0)));
    floats.extend(padded(channels.poke_at));
    floats.extend([channels.look[0], channels.look[1], 0.0, 0.0]);
    floats.extend(bound(plush, skeleton, &world, [wide, tall, wide]));
    floats.extend([world.s * tall.min(wide), 0.0, 0.0, 0.0]);
    let mut out = [0_u8; RIG_BYTES];
    for (bytes, f) in out.chunks_exact_mut(4).zip(floats) {
        bytes.copy_from_slice(&f.to_le_bytes());
    }
    out
}

pub(crate) fn affine(f: impl Fn([f32; 3]) -> [f32; 3]) -> Vec<f32> {
    let o = f([0.0; 3]);
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let columns = axes.map(|e| {
        let c = f(e);
        [c[0] - o[0], c[1] - o[1], c[2] - o[2], 0.0]
    });
    columns
        .into_iter()
        .flatten()
        .chain([o[0], o[1], o[2], 1.0])
        .collect()
}

fn padded(v: [f32; 3]) -> [f32; 4] {
    [v[0], v[1], v[2], 0.0]
}

fn bound(plush: &Plush, skeleton: &PlushRigSkeleton, world: &Frame, stretch: [f32; 3]) -> [f32; 4] {
    let [low, high] = plush.bounds(skeleton);
    let mid = [
        f32::midpoint(low[0], high[0]) * stretch[0],
        f32::midpoint(low[1], high[1]) * stretch[1],
        f32::midpoint(low[2], high[2]) * stretch[2],
    ];
    let half: f32 = low
        .iter()
        .zip(high)
        .map(|(l, h)| (h - l) * 0.5)
        .map(|d| d * d)
        .sum::<f32>()
        .sqrt();
    let most = stretch.iter().copied().fold(0.0, f32::max);
    let centre = world.apply(mid);
    [
        centre[0],
        centre[1],
        centre[2],
        world.s * (most * half + MARGIN),
    ]
}
