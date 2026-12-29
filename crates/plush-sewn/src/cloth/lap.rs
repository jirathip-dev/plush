use loom_render::{Mat4, Vec3};

use super::drape::{Drape, ROWS};
use super::hang::{Falling, Net};
use crate::count::{float, mirrored, mix, step};
use crate::doll::Doll;
use crate::form::field::hit;
use crate::form::solid::placed;
use crate::pattern::{Bone, Form};

const SLOPE: f32 = 2.5;
const FALL: f32 = 1.1;
const SPOTS: usize = 28;
const BEADS: usize = 5;
const SWELL: f32 = 0.088;

#[derive(Clone, Copy, Debug)]
pub(super) struct Bead {
    bone: Bone,
    pair: bool,
    at: Vec3,
    round: f32,
}

pub(super) fn beads(doll: &Doll, on: &[Bone], waist: f32) -> Vec<Bead> {
    let pieces = doll.pattern.pieces.iter();
    let pieces = pieces.filter(|own| on.contains(&own.bone) && !own.loose && !own.hollow);
    let beads = pieces.filter(|own| own.sound()).flat_map(|piece| {
        let world = doll.field.frame(piece.bone) * placed(piece);
        spots(piece.form).into_iter().map(move |(p, round)| Bead {
            bone: piece.bone,
            pair: piece.pair,
            at: world.transform_point3(p * Vec3::new(1.0, 1.0, piece.flat)),
            round: round * piece.flat.min(1.0),
        })
    });
    beads
        .filter(|bead| bead.bone != Bone::Hips || bead.at.y < waist)
        .collect()
}

fn spots(form: Form) -> Vec<(Vec3, f32)> {
    if let Form::Bar { to, from, end } | Form::Pin { to, from, end } = form.hull() {
        let share = |i| float(i) / float(BEADS - 1);
        let bead = |i| (to * share(i), mix(from, end, share(i)));
        return (0..BEADS).map(bead).collect();
    }
    let (_, reach) = form.reach();
    let spot = |i| {
        let y = 1.0 - (2.0 * float(i) + 1.0) / float(SPOTS);
        let (sin, cos) = (float(i) * 2.399_963).sin_cos();
        let dir = Vec3::new(sin, 0.0, cos) * (1.0 - y * y).sqrt() + Vec3::Y * y;
        hit(dir * reach, -dir, reach, |p| form.distance(p)).map(|at| (at, 0.0))
    };
    (0..SPOTS).filter_map(spot).collect()
}

#[derive(Clone, Copy, Debug)]
struct Tent {
    top: Vec3,
    blunt: f32,
}

struct Way {
    half: f32,
    give: f32,
    swell: f32,
    parts: usize,
}

pub(super) struct Lap {
    tents: Vec<Tent>,
    floor: f32,
}

impl Lap {
    pub(super) fn new(
        beads: &[Bead],
        bars: impl Iterator<Item = (Vec3, Form)>,
        [margin, floor]: [f32; 2],
        motion: &impl Fn(Bone, bool) -> Mat4,
    ) -> Self {
        let tent = |at: Vec3, round: f32| {
            let round = round + margin;
            let steep = SLOPE.hypot(1.0);
            let blunt = round * (steep - 1.0) / SLOPE;
            Tent {
                top: at + Vec3::Y * (round * steep),
                blunt: blunt * blunt,
            }
        };
        let own = beads.iter().flat_map(|bead| {
            let sides = [true, false].into_iter();
            let sides = sides.filter(|right| *right || bead.pair);
            sides.map(|right| {
                let at = if right { bead.at } else { mirrored(bead.at) };
                tent(motion(bead.bone, right).transform_point3(at), bead.round)
            })
        });
        let bars = bars.flat_map(|(from, form)| {
            let spots = spots(form).into_iter();
            spots.map(move |(p, round)| (from + p, round))
        });
        let mut tents: Vec<Tent> = own.collect();
        tents.extend(bars.map(|(at, round)| tent(at, round)));
        tents.sort_by(|a, b| b.top.y.total_cmp(&a.top.y));
        Self { tents, floor }
    }

    fn top(&self, p: Vec3) -> f32 {
        let mut high = self.floor;
        for tent in &self.tents {
            if tent.top.y <= high {
                break;
            }
            let off = p - tent.top;
            let far = off.x.mul_add(off.x, off.z * off.z) + tent.blunt;
            high = high.max(tent.top.y - SLOPE * far.sqrt());
        }
        high
    }

    fn lift(&self, p: Vec3) -> f32 {
        (self.top(p) - p.y).max(0.0)
    }

    fn along(&self, p: Vec3, out: Vec3, half: f32) -> f32 {
        let (sin, cos) = half.sin_cos();
        let (back, side) = (out * (sin * sin), out.cross(Vec3::Y) * (sin * cos));
        let edges = [p, p + side - back, p - side - back];
        edges.into_iter().map(|p| self.top(p)).fold(0.0, f32::max)
    }

    fn laid(
        &self,
        [from, middle]: [Vec3; 2],
        rest: &[Vec3; ROWS + 1],
        way: &Way,
    ) -> [Vec3; ROWS + 1] {
        let Way {
            half,
            give,
            swell,
            parts,
        } = *way;
        let out = (from - middle).with_y(0.0);
        let dir = out.normalize_or(Vec3::Z);
        let runs = rest.iter().zip(rest.iter().skip(1));
        let long: f32 = runs.map(|(a, b)| a.distance(*b)).sum();
        let over = (0..=parts).map(|part| {
            let p = from + dir * (long * (1.0 + give) * float(part) / float(parts));
            let hung = from.y - FALL * p.distance(from);
            let high = self.along(p, out + p - from, half);
            p.with_y(high.max(hung))
        });
        let path: Vec<Vec3> = std::iter::once(from).chain(over).collect();
        let on = |far: f32| {
            let mut left = far;
            for (a, b) in path.iter().zip(path.iter().skip(1)) {
                let run = a.distance(*b);
                if left <= run {
                    return a.lerp(*b, left / run.max(1e-6));
                }
                left -= run;
            }
            path.last().copied().unwrap_or(from)
        };
        let give = (0..3).fold(1.0, |own, _| {
            let short = (on(long * own).y - self.floor) / long.max(1e-4);
            (own + short).min(1.0 + give)
        });
        let (mut far, mut was) = (0.0, rest[0]);
        let mut laid = rest.map(|p| {
            far += p.distance(was) * give;
            was = p;
            on(far)
        });
        laid[1].y += (self.top(laid[1]) - self.floor).clamp(0.0, swell);
        laid
    }
}

impl Drape {
    pub(super) fn laid(
        &self,
        tops: impl Iterator<Item = Vec3>,
        rest: &Net,
        falling: &Falling,
        rounds: u8,
    ) -> Net {
        let Falling {
            body, margin, lap, ..
        } = falling;
        let way = Way {
            half: (self.bearing(self.share(1)) - self.bearing(0.0)) * 0.5,
            give: step(0.7, 0.9, self.garment.length),
            swell: (SWELL * body.doll.field.unit - margin).max(0.0),
            parts: 5 + 3 * usize::from(rounds),
        };
        let strands = tops.zip(rest);
        let strands = strands.map(|(top, was)| lap.laid([top, body.middle], was, &way));
        let mut net: Net = strands.collect();
        self.over(&mut net, lap, 1.0);
        self.clear(&mut net, body, *margin);
        for p in net.iter_mut().flat_map(|strand| strand.iter_mut().skip(1)) {
            p.y = p.y.max(lap.floor);
        }
        net
    }

    pub(super) fn over(&self, net: &mut Net, lap: &Lap, by: f32) {
        if by <= 0.0 {
            return;
        }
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
                    let lift = lap.lift(p) * by;
                    if lift <= 0.0 {
                        continue;
                    }
                    let held = || square.iter().take(corners).filter(|(_, r)| *r > 0);
                    let under = |&(c, r): &(usize, usize)| {
                        let own = (p.y + lift - at(c, r).y).max(0.0);
                        if row == 1 { 1.0 } else { own }
                    };
                    let share = lift * float(corners) / held().map(under).sum::<f32>().max(1e-6);
                    for &(c, r) in held() {
                        if let Some(q) = net.get_mut(c).and_then(|strand| strand.get_mut(r)) {
                            q.y = q.y.max(at(c, r).y + under(&(c, r)) * share);
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wrap_lies_on_the_stem_of_a_pin_whose_knob_is_thinner() {
        let to = Vec3::X;
        let ends = |from, end| {
            let spots = spots(Form::Pin { to, from, end });
            [spots.first().copied(), spots.last().copied()]
        };
        let on = |first, last| [Some((Vec3::ZERO, first)), Some((to, last))];
        assert_eq!(ends(0.2, 0.05), on(0.2, 0.2));
        assert_eq!(ends(0.05, 0.2), on(0.05, 0.2));
    }
}
