use std::f32::consts::TAU;

use loom_render::Vec3;

const POLE: u32 = 911;
const FRONT: u32 = 1777;
const BACK: u32 = 2887;

pub(super) struct Tuft {
    pub(super) cell: [u32; 3],
    pub(super) to: Vec3,
    pub(super) lean: Vec3,
    pub(super) bend: f32,
}

fn part(bits: u32) -> f32 {
    let [_, high, middle, low] = bits.to_be_bytes().map(f32::from);
    (high * 65_536.0 + middle * 256.0 + low) / 16_777_216.0
}

pub(super) fn hash(at: [u32; 3], salt: u32) -> Vec3 {
    let start = |c: u32| {
        c.wrapping_add(salt)
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223)
    };
    let round = |[x, y, z]: [u32; 3]| {
        let x = x.wrapping_add(y.wrapping_mul(z));
        let y = y.wrapping_add(z.wrapping_mul(x));
        [x, y, z.wrapping_add(x.wrapping_mul(y))]
    };
    let once = round(at.map(start)).map(|c| c ^ (c >> 16));
    Vec3::from_array(round(once).map(|c| part(c >> 8)))
}

#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    reason = "a float to int cast saturates, as the one in loom's shader does"
)]
fn cell(low: f32) -> i32 {
    low as i32
}

fn beside(from: i32, by: i32) -> u32 {
    u32::from_ne_bytes(from.wrapping_add(by).to_ne_bytes())
}

fn across(way: Vec3) -> Vec3 {
    let other = if way.x.abs() > 0.7 { Vec3::Y } else { Vec3::X };
    way.cross(other).normalize_or(Vec3::Z)
}

fn carried(way: Vec3, from: Vec3, to: Vec3) -> Vec3 {
    way - (from + to) * (way.dot(to) / (1.0 + from.dot(to)))
}

pub(super) fn nearest(at: Vec3, normal: Vec3) -> Tuft {
    let low = at.floor();
    let base = low.to_array().map(cell);
    let mut best = (f32::MAX, Vec3::ZERO, [0; 3]);
    let steps = [(-1, -1.0), (0, 0.0), (1, 1.0)];
    for (z, up) in steps {
        for (y, over) in steps {
            for (x, aside) in steps {
                let [i, j, k] = base;
                let cell = [beside(i, x), beside(j, y), beside(k, z)];
                let middle = low + Vec3::new(aside, over, up) + 0.15 + 0.7 * hash(cell, 0);
                let to = middle - at;
                if to.length_squared() < best.0 {
                    best = (to.length_squared(), to, cell);
                }
            }
        }
    }
    let (_, to, cell) = best;
    let faces = hash(cell, POLE);
    let up = faces.x * 2.0 - 1.0;
    let (sin, cos) = (TAU * faces.y).sin_cos();
    let wide = (1.0 - up * up).max(0.0).sqrt();
    let pole = Vec3::new(cos * wide, up, sin * wide);
    let behind = pole.dot(normal) < 0.0;
    let facing = if behind { -pole } else { pole };
    let chance = hash(cell, if behind { BACK } else { FRONT });
    let (sin, cos) = (TAU * chance.x).sin_cos();
    let aside = across(facing);
    let lean = aside * cos + facing.cross(aside) * sin;
    Tuft {
        cell,
        to,
        lean: carried(lean, facing, normal).normalize_or(across(normal)),
        bend: chance.y,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Told = ([[f32; 3]; 2], [[f32; 3]; 2], f32);

    fn agrees(told: &[Told], near: f32) {
        for &([at, normal], [to, lean], bend) in told {
            let own = nearest(at.into(), normal.into());
            assert!(own.to.distance(to.into()) < near, "{at:?}: {:?}", own.to);
            assert!(
                own.lean.distance(lean.into()) < 1e-4,
                "{at:?}: {:?}",
                own.lean
            );
            assert!((own.bend - bend).abs() < 1e-6, "{at:?}: {}", own.bend);
        }
    }

    #[test]
    fn a_tuft_lies_where_loom_puts_it() {
        let told = [
            (
                [
                    [19.052_36, 7.306_541_4, 24.272_652],
                    [0.103_180_31, -0.450_211_67, 0.886_940_4],
                ],
                [
                    [0.283_214_54, -0.062_086_668, -0.562_917_2],
                    [0.884_956, 0.448_644_7, 0.124_782_965],
                ],
                0.312_343_84,
            ),
            (
                [
                    [1.155_628_2, 2.473_579_4, 37.604_553],
                    [-0.657_890_1, -0.609_785, 0.441_976],
                ],
                [
                    [0.579_304_93, -0.228_980_14, -0.162_284_63],
                    [-0.706_357_66, 0.296_051_5, -0.642_971_5],
                ],
                0.738_241_85,
            ),
            (
                [
                    [15.204_216, -12.343_721, 6.810_856],
                    [-0.876_439_45, -0.449_075_9, 0.173_737_26],
                ],
                [
                    [0.331_602_6, 0.099_203_1, -0.565_496_7],
                    [0.089_613_03, -0.506_636_6, -0.857_489_8],
                ],
                0.352_165_1,
            ),
        ];
        agrees(&told, 1e-4);
    }

    #[test]
    fn a_tuft_far_from_the_middle_lies_where_loom_puts_it() {
        let told = [
            (
                [
                    [38_926.45, 8_611.108, 32_016.88],
                    [-0.679_368_14, 0.317_326_8, -0.661_636_3],
                ],
                [
                    [0.176_552_73, -0.319_164_72, 0.388_072_04],
                    [0.728_127_54, 0.179_645_91, -0.661_481_44],
                ],
                0.094_386_04,
            ),
            (
                [
                    [-18_770.313, -43_321.73, -4_303.046_4],
                    [-0.592_996_5, 0.216_464_13, 0.775_563_36],
                ],
                [
                    [-0.230_349_48, 0.146_748_36, -0.421_301_45],
                    [0.298_527_54, -0.835_441_7, 0.461_430_97],
                ],
                0.470_321_3,
            ),
        ];
        agrees(&told, 1e-2);
    }
}
