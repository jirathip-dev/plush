use loom_render::{Skin, Vec3};

use crate::count::float;
use crate::needle::kit::{Bead, Kit};
use crate::needle::sheet::{Line, Sheet};

impl Kit<'_> {
    pub(crate) fn stitches(
        &mut self,
        path: &[(Vec3, Vec3)],
        [gap, long, round]: [f32; 3],
        skin: &dyn Fn(Vec3, Vec3) -> Skin,
    ) {
        let total: f32 = lengths(path).sum();
        let count = crate::count::whole(total / gap.max(1e-3), 400).max(1);
        let even = total / float(count);
        for i in 0..count {
            let Some((at, up, along)) = walk(path, (float(i) + 0.5) * even) else {
                continue;
            };
            let across = (up.cross(along) + along * 0.35).normalize_or(Vec3::X);
            let skin = skin(at, up);
            let bead = |t: f32, lift: f32, share: f32| Bead {
                at: at + across * (long * t) + up * (round * lift),
                up,
                round: round * share,
                skin,
            };
            let beads = [
                bead(-0.5, -0.8, 0.7),
                bead(0.0, 0.7, 1.05),
                bead(0.5, -0.8, 0.7),
            ];
            self.tube(&beads, 3, false);
        }
    }

    pub(crate) fn hem(
        &mut self,
        path: &[(Vec3, Vec3)],
        closed: bool,
        round: f32,
        skin: &dyn Fn(Vec3, Vec3) -> Skin,
    ) {
        let total: f32 = lengths(path).sum();
        let count = crate::count::whole(total / (round * 3.8).max(1e-3), 160).max(3);
        let even = total / float(if closed { count } else { count - 1 });
        let beads: Vec<Bead> = (0..count)
            .filter_map(|i| walk(path, (float(i) * even).min(total * 0.9999)))
            .map(|(at, up, _)| Bead {
                at: at - up * (round * 0.35),
                up,
                round,
                skin: skin(at, up),
            })
            .collect();
        self.tube(&beads, 4, closed);
    }
}

fn lengths(path: &[(Vec3, Vec3)]) -> impl Iterator<Item = f32> + '_ {
    path.iter()
        .zip(path.iter().skip(1))
        .map(|((a, _), (b, _))| a.distance(*b))
}

fn walk(path: &[(Vec3, Vec3)], far: f32) -> Option<(Vec3, Vec3, Vec3)> {
    let mut left = far;
    for ((a, up_a), (b, up_b)) in path.iter().zip(path.iter().skip(1)) {
        let long = a.distance(*b);
        if left <= long && long > 0.0 {
            let t = left / long;
            let up = up_a.lerp(*up_b, t).normalize_or(Vec3::Y);
            return Some((a.lerp(*b, t), up, (*b - *a) / long));
        }
        left -= long;
    }
    None
}

pub(crate) fn path(sheet: &Sheet, line: &Line) -> Vec<(Vec3, Vec3)> {
    let mut points: Vec<(Vec3, Vec3)> = line
        .points
        .iter()
        .map(|&corner| (sheet.place(corner), sheet.facing(corner)))
        .collect();
    let count = points.len();
    for _ in 0..2 {
        let old = points.clone();
        let at = |i: usize| old.get(i % count.max(1)).copied().unwrap_or_default();
        for (i, point) in points.iter_mut().enumerate() {
            if line.closed || (i > 0 && i + 1 < count) {
                let (before, after) = (at(i + count - 1), at(i + 1));
                point.0 = point.0 * 0.5 + (before.0 + after.0) * 0.25;
            }
        }
    }
    if line.closed
        && let Some(&first) = points.first()
    {
        points.push(first);
    }
    points
}
