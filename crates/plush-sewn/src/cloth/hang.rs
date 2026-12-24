use loom_render::{Mat4, Vec3};

use super::drape::{Drape, ROWS, held_to, lies_on};
use super::posed::Posed;
use crate::count::{float, step};
use crate::doll::Doll;
use crate::form::joints::{Frames, joint};
use crate::pattern::Bone;

struct Falling<'a> {
    body: &'a Posed<'a>,
    margin: f32,
    floor: f32,
}

impl Falling<'_> {
    fn on(&self, from: Vec3, dir: Vec3, long: f32) -> Vec3 {
        const PARTS: usize = 3;
        let run = long / float(PARTS);
        if run < 1e-6 {
            return from;
        }
        let dir = dir.normalize_or(Vec3::NEG_Y);
        let aside = (dir.with_y(0.0) + self.body.out(from) * 0.15) * (run * 0.5);
        let mut at = from;
        for _ in 0..PARTS {
            let mut next = at + dir * run;
            for _ in 0..2 {
                next = self.clear_of(next);
                let gone = next - at;
                if gone.length() < run * 0.8 {
                    next = at + (gone + aside).normalize_or(dir) * run;
                }
            }
            at = self.clear_of(next);
        }
        at
    }

    fn clear_of(&self, p: Vec3) -> Vec3 {
        let p = p + self.body.push(p, self.margin);
        p.with_y(p.y.max(self.floor))
    }
}

type Net = Vec<[Vec3; ROWS + 1]>;

impl Drape {
    fn net(&self, at: impl Fn(Vec3, usize) -> Vec3) -> Net {
        let strand = |column: usize| {
            std::array::from_fn(|row| {
                at(
                    self.place(self.share(column), float(row) / float(ROWS)),
                    row,
                )
            })
        };
        (0..self.columns).map(strand).collect()
    }

    fn beside(&self, column: usize, by: usize) -> usize {
        if self.closed() {
            (column + by) % self.columns
        } else {
            (column + by).min(self.columns - 1)
        }
    }

    pub(crate) fn hang(
        &self,
        doll: &Doll,
        frames: &Frames,
        palette: &[Mat4],
        rounds: u8,
    ) -> Vec<Mat4> {
        let own = |bone, right| {
            let slot = palette.get(joint(bone, right));
            slot.copied().unwrap_or(Mat4::IDENTITY)
        };
        let unit = doll.field.unit;
        let rest = self.net(|p, _| p);
        let hips = own(Bone::Hips, false);
        let still = frames.stand * doll.rest.stand.inverse();
        let upright = step(0.35, 0.95, hips.y_axis.y);
        let body = Posed::new(doll, lies_on(doll, self.collar()), &own);
        let falling = Falling {
            body: &body,
            margin: (self.garment.lift() + 0.014) * unit,
            floor: 0.024 * unit,
        };
        let turned = |v: Vec3| {
            let hung = still.transform_vector3(v);
            let held = hips.transform_vector3(v) + Vec3::NEG_Y * (v.length() * 0.6);
            held.lerp(hung, upright)
        };
        let fall = |strand: &[Vec3; ROWS + 1]| {
            let mut at = hips.transform_point3(strand[0]);
            let mut was = strand[0];
            strand.map(|p| {
                at = falling.on(at, turned(p - was), (p - was).length());
                was = p;
                at
            })
        };
        let waist = net_top(&rest, hips);
        let sits = upright > 0.5 && waist < self.long * 0.8;
        let mut net: Net = rest.iter().map(fall).collect();
        for _ in 0..rounds {
            self.even(&mut net);
            self.clear(&mut net, &body, falling.margin);
            if sits {
                self.over(&mut net, &body, falling.margin);
            }
            for (strand, was) in net.iter_mut().zip(&rest) {
                held_to(strand, was);
                self.lie(strand, falling.floor, upright);
            }
        }
        self.clear(&mut net, &body, falling.margin);
        for _ in 0..usize::from(sits) {
            self.over(&mut net, &body, falling.margin);
        }
        for strand in &mut net {
            self.lie(strand, falling.floor, upright);
        }
        self.turned(&rest, &net, falling.floor)
    }

    fn lie(&self, strand: &mut [Vec3; ROWS + 1], floor: f32, upright: f32) {
        let mut above = strand[0];
        let (high, least) = (strand[0].y, 0.04 * self.long * upright);
        for p in strand.iter_mut().skip(1) {
            let flat = 1.0 - (above - *p).normalize_or(Vec3::Y).y.abs();
            if upright > 0.5 {
                p.y = p.y.min(above.y + least).min(high - least);
            }
            p.y = p.y.max(floor + self.deep() * flat);
            above = *p;
        }
    }

    fn over(&self, net: &mut Net, body: &Posed, margin: f32) {
        let old = net.clone();
        let at = |column: usize, row: usize| {
            let strand = old.get(column).and_then(|strand| strand.get(row));
            strand.copied().unwrap_or_default()
        };
        for column in 0..self.columns {
            let right = self.beside(column, 1);
            for row in 1..=ROWS {
                let here = at(column, row);
                let square = [
                    (column, row),
                    (right, row),
                    (column, row - 1),
                    (right, row - 1),
                ];
                let middle = square
                    .iter()
                    .fold(Vec3::ZERO, |sum, &(c, r)| sum + at(c, r))
                    * 0.25;
                let edge = (here + at(right, row)) * 0.5;
                let own = [(here, 1), (edge, 2), (middle, 4)];
                for (p, corners) in own {
                    let lift = body.lift(p, margin);
                    for &(c, r) in square.iter().take(corners).filter(|(_, r)| *r > 0) {
                        if let Some(q) = net.get_mut(c).and_then(|strand| strand.get_mut(r)) {
                            q.y = q.y.max(at(c, r).y + lift);
                        }
                    }
                }
            }
        }
    }

    fn clear(&self, net: &mut Net, body: &Posed, margin: f32) {
        let old = net.clone();
        let at = |column: usize, row: usize| {
            let strand = old.get(column).and_then(|strand| strand.get(row));
            strand.copied().unwrap_or_default()
        };
        let mut moves = vec![[(Vec3::ZERO, 0.0_f32); ROWS + 1]; self.columns];
        let mut add = |column: usize, row: usize, by: Vec3| {
            let slot = moves.get_mut(column).and_then(|m| m.get_mut(row));
            if let Some((sum, most)) = slot.filter(|_| row > 0) {
                let long = by.length();
                *sum += by * long;
                *most += long;
            }
        };
        for column in 0..self.columns {
            let right = self.beside(column, 1);
            for row in 1..=ROWS {
                let here = at(column, row);
                add(column, row, body.push(here, margin));
                for (other, other_row) in [(right, row), (column, row - 1)] {
                    let by = body.push((here + at(other, other_row)) * 0.5, margin);
                    if by != Vec3::ZERO {
                        add(column, row, by);
                        add(other, other_row, by);
                    }
                }
                let corners = [
                    (column, row),
                    (right, row),
                    (column, row - 1),
                    (right, row - 1),
                ];
                let middle = corners
                    .iter()
                    .fold(Vec3::ZERO, |sum, &(c, r)| sum + at(c, r));
                let by = body.push(middle * 0.25, margin);
                if by != Vec3::ZERO {
                    for (c, r) in corners {
                        add(c, r, by);
                    }
                }
            }
        }
        for (strand, moves) in net.iter_mut().zip(moves) {
            for (p, (sum, most)) in strand.iter_mut().zip(moves) {
                if most > 0.0 {
                    *p += sum / most;
                }
            }
        }
    }

    fn even(&self, net: &mut Net) {
        let old = net.clone();
        let before = if self.closed() { self.columns - 1 } else { 0 };
        for (column, strand) in net.iter_mut().enumerate() {
            let last = if self.closed() {
                self.beside(column, before)
            } else {
                column.saturating_sub(1)
            };
            let sides = old.get(last).zip(old.get(self.beside(column, 1)));
            let Some((left, right)) = sides else { continue };
            for ((p, a), b) in strand.iter_mut().zip(left).zip(right).skip(1) {
                *p = p.lerp((*a + *b) * 0.5, 0.3);
            }
        }
    }

    fn turned(&self, rest: &Net, net: &Net, floor: f32) -> Vec<Mat4> {
        let mut joints = Vec::with_capacity(self.joints());
        for column in 0..self.columns {
            for row in 1..=ROWS {
                let frame = |net: &Net, floor| self.frame(net, [column, row], floor);
                joints.push(frame(net, floor) * frame(rest, f32::MIN).inverse());
            }
        }
        joints
    }

    fn frame(&self, net: &Net, [column, row]: [usize; 2], floor: f32) -> Mat4 {
        let at = |column: usize, row: usize| {
            let strand = net.get(column).and_then(|strand| strand.get(row));
            strand.copied().unwrap_or_default()
        };
        let left = if self.closed() {
            self.beside(column, self.columns - 1)
        } else {
            column.saturating_sub(1)
        };
        let aside = at(self.beside(column, 1), row) - at(left, row);
        let here = at(column, row);
        let before = here - at(column, row - 1);
        let after = at(column, (row + 1).min(ROWS)) - here;
        let lies = step(0.22, 0.10, (here.y - floor) / self.long.max(1e-3));
        let down = after + before * if row < ROWS { 1.0 - lies } else { 1.0 };
        let down = down.normalize_or(Vec3::NEG_Y);
        let aside = (aside - down * aside.dot(down)).normalize_or(down.any_orthonormal_vector());
        let out = down.cross(aside);
        Mat4::from_cols(
            aside.extend(0.0),
            down.extend(0.0),
            out.extend(0.0),
            at(column, row).extend(1.0),
        )
    }
}

fn net_top(rest: &Net, hips: Mat4) -> f32 {
    let tops = rest.iter().filter_map(|strand| strand.first());
    let tops = tops.map(|p| hips.transform_point3(*p).y);
    tops.fold(f32::MAX, f32::min)
}
