use loom_render::{Mat4, Vec3};

use super::bend::narrow;

const ROUNDS: u32 = 30;
const ABOVE: f64 = 4.0;
const HALF: f64 = 1e-18;

type Square = [[f64; 4]; 4];

fn dot(one: [f64; 4], other: [f64; 4]) -> f64 {
    one.into_iter().zip(other).map(|(one, own)| one * own).sum()
}

fn even(own: Square) -> Option<Square> {
    let most = own.as_flattened().iter();
    let most = most.fold(0.0_f64, |most, own| most.max(own.abs()));
    (most > 0.0).then(|| own.map(|row| row.map(|own| own / most)))
}

fn spread(ways: impl Iterator<Item = ([Vec3; 2], f64)>) -> [[f64; 3]; 3] {
    let mut sum = [[0.0; 3]; 3];
    for ([from, to], weight) in ways {
        let [from, to] = [from, to].map(|way| way.to_array().map(f64::from));
        for (sum, from) in sum.iter_mut().zip(from) {
            for (sum, to) in sum.iter_mut().zip(to) {
                *sum += from * to * weight;
            }
        }
    }
    sum
}

fn matrix([x, y, z, w]: [f64; 4]) -> Mat4 {
    let own = [
        [
            w * w + x * x - y * y - z * z,
            2.0 * (x * y + w * z),
            2.0 * (x * z - w * y),
        ],
        [
            2.0 * (x * y - w * z),
            w * w - x * x + y * y - z * z,
            2.0 * (y * z + w * x),
        ],
        [
            2.0 * (x * z + w * y),
            2.0 * (y * z - w * x),
            w * w - x * x - y * y + z * z,
        ],
    ];
    let [x, y, z] = own.map(|way| Vec3::from(way.map(narrow)).extend(0.0));
    Mat4::from_cols(x, y, z, Vec3::ZERO.extend(1.0))
}

pub(super) fn turn(ways: impl Iterator<Item = ([Vec3; 2], f64)>) -> Mat4 {
    let [[xx, xy, xz], [yx, yy, yz], [zx, zy, zz]] = spread(ways);
    let own = [
        [xx - yy - zz, xy + yx, zx + xz, yz - zy],
        [xy + yx, yy - xx - zz, yz + zy, zx - xz],
        [zx + xz, yz + zy, zz - xx - yy, xy - yx],
        [yz - zy, zx - xz, xy - yx, xx + yy + zz],
    ];
    let Some([mut x, mut y, mut z, mut w]) = even(own) else {
        return Mat4::IDENTITY;
    };
    for long in [&mut x[0], &mut y[1], &mut z[2], &mut w[3]] {
        *long += ABOVE;
    }
    let mut best = [x, y, z, w];
    for _ in 0..ROUNDS {
        let next = best.map(|row| best.map(|other| dot(row, other)));
        best = even(next).unwrap_or(best);
    }
    let [x, y, z, w] = best;
    let longest = |one: [f64; 4], other: [f64; 4]| {
        let further = dot(other, other) > dot(one, one);
        if further { other } else { one }
    };
    let best = if dot(w, w) > HALF {
        w
    } else {
        [y, z].into_iter().fold(x, longest)
    };
    let long = dot(best, best).sqrt();
    matrix(best.map(|own| own / long))
}

#[cfg(test)]
mod tests;
