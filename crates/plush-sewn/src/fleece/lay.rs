use loom_render::{Root, Vec3, Vertex, Worn};

use super::strand::{Place, Points};
use super::{Pelt, corner};
use crate::count::{float, step};
use crate::stuff::Wool;

const LEFT_STANDING: f32 = 0.15;
const WET_DRAW: f32 = 0.7;
const WET_DARK: f32 = 0.45;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Lay<'a> {
    pub(crate) vertices: &'a [Vertex],
    pub(crate) worn: &'a [Worn],
}

#[derive(Clone, Copy, Debug, Default)]
struct Touch {
    pressed: f32,
    wet: f32,
    away: Vec3,
}

fn touched(worn: &[Worn], at: Vec3) -> Touch {
    let mut most = Touch::default();
    for mark in worn.iter().filter(|mark| mark.radius > 0.0) {
        let away = (at - mark.at) / mark.radius;
        let much = 1.0 - step(0.5, 1.0, away.length());
        most.wet = most.wet.max(much * mark.wet);
        if much * mark.pressed > most.pressed {
            most.pressed = much * mark.pressed;
            most.away = away;
        }
    }
    most
}

fn along(way: Vec3, normal: Vec3) -> Vec3 {
    way - normal * way.dot(normal)
}

impl Touch {
    fn moves(&self, off: Vec3, normal: Vec3, middle: Vec3) -> Vec3 {
        let off = off.lerp(middle, WET_DRAW * self.wet * (1.0 - self.pressed));
        if self.pressed <= 0.0 {
            return off;
        }
        let (long, high) = (off.length(), off.dot(normal));
        let left = high * (1.0 + (LEFT_STANDING - 1.0) * self.pressed);
        let flat = along(off, normal);
        let pushed = flat + along(self.away, normal) * (2.0 * high * self.pressed);
        let wide = (long * long - left * left).max(0.0).sqrt();
        pushed.normalize_or(flat.normalize_or(normal.any_orthonormal_vector())) * wide
            + normal * left
    }
}

fn axes(normal: Vec3, edge: Vec3) -> [Vec3; 3] {
    let edge = along(edge, normal);
    let edge = edge.normalize_or(normal.any_orthonormal_vector());
    [edge, normal.cross(edge), normal]
}

impl Lay<'_> {
    pub(super) fn laid(
        &self,
        pelt: &Pelt,
        wool: &Wool,
        (root, place): (&Root, &Place),
        (points, colour): (Points, [f32; 3]),
    ) -> Option<(Points, [f32; 3])> {
        let bent = Pelt {
            vertices: self.vertices,
            ..*pelt
        };
        let there = bent.place(root)?;
        let edge = |vertices| {
            let [first, second, _] = root.corners.map(|own| corner(vertices, own));
            Some(second?.0 - first?.0)
        };
        let from = axes(place.normal, edge(pelt.vertices)?);
        let to = axes(there.normal, edge(self.vertices)?);
        let touch = touched(self.worn, place.at);
        let off = |[x, y, z, _]: [f32; 4]| Vec3::new(x, y, z) - place.at;
        let reach = |points: &Points| {
            points
                .iter()
                .map(|own| off(*own).length())
                .fold(0.0, f32::max)
        };
        let middle = wool.middle(place);
        let short = (reach(&points) / reach(&middle).max(f32::MIN_POSITIVE)).min(1.0);
        let last = float(points.len() - 1);
        let mut line = middle.iter().enumerate();
        let points = points.map(|point| {
            let own = off(point);
            let onto = line.next().map_or(own, |(slot, to)| {
                own.lerp(off(*to) * short, float(slot) / last)
            });
            let off = touch.moves(own, place.normal, onto);
            let along = from.map(|way| off.dot(way)).into_iter().zip(to);
            let at = there.at + along.map(|(far, way)| way * far).sum::<Vec3>();
            at.extend(point[3]).to_array()
        });
        Some((points, colour.map(|c| c * (1.0 - WET_DARK * touch.wet))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mark(at: Vec3, pressed: f32, wet: f32) -> Worn {
        let radius = 0.2;
        Worn {
            at,
            radius,
            pressed,
            wet,
        }
    }

    #[test]
    fn a_mark_counts_whole_to_half_its_radius_and_then_less() {
        let marks = [
            mark(Vec3::ZERO, 0.8, 0.2),
            mark(Vec3::X * 0.1, 0.4, 0.9),
            Worn::default(),
        ];
        let at = |x: f32| touched(&marks, Vec3::X * x);
        assert!((at(0.05).pressed - 0.8).abs() < 1e-6 && (at(0.05).wet - 0.9).abs() < 1e-6);
        assert!((at(0.05).away - Vec3::X * 0.25).length() < 1e-6);
        assert!((at(-0.15).pressed - 0.4).abs() < 1e-6);
        assert!(at(0.35).pressed <= 0.0 && at(0.35).wet <= 0.0);
        assert!((touched(&marks[..1], Vec3::Y * 0.15).pressed - 0.4).abs() < 1e-6);
    }

    #[test]
    fn a_mark_counts_by_the_share_of_its_radius_however_large_or_small_that_is() {
        for radius in [1e-25, 1e-20, 1.0, 1e18, 1e20, 3e38] {
            for way in [Vec3::X, Vec3::NEG_Y, Vec3::Z] {
                for (share, much) in [(0.0, 1.0), (0.3, 1.0), (0.75, 0.5), (1.1, 0.0)] {
                    let mark = Worn {
                        radius,
                        ..mark(way * radius * share, 0.6, 1.0)
                    };
                    let own = touched(&[mark], Vec3::ZERO);
                    assert!((own.wet - much).abs() < 1e-5, "{radius}, {share}");
                    assert!((own.pressed - 0.6 * much).abs() < 1e-5);
                    let away = if much > 0.0 { way * -share } else { Vec3::ZERO };
                    assert!(own.away.distance(away) < 1e-5, "{radius}: {own:?}");
                }
            }
        }
    }

    #[test]
    fn a_pressed_point_lies_down_away_from_the_middle_and_keeps_its_length() {
        let off = Vec3::new(0.01, 0.05, 0.0);
        for pressed in [0.0, 0.3, 0.7, 1.0] {
            let touch = Touch {
                pressed,
                wet: 0.0,
                away: Vec3::Z,
            };
            let moved = touch.moves(off, Vec3::Y, Vec3::X);
            assert!((moved.length() - off.length()).abs() < 1e-6);
            assert!((moved.y - 0.05 * (1.0 - 0.85 * pressed)).abs() < 1e-6);
            assert!(pressed <= 0.0 || moved.z > 0.0, "{moved}");
        }
        let still = Touch::default().moves(off, Vec3::Y, Vec3::X);
        assert!(still.distance(off) < 1e-8);
        let straight = Touch {
            pressed: 1.0,
            ..Touch::default()
        };
        let moved = straight.moves(Vec3::Y, Vec3::Y, Vec3::X);
        assert!((moved.length() - 1.0).abs() < 1e-6 && (moved.y - 0.15).abs() < 1e-6);
    }

    #[test]
    fn a_wet_point_goes_most_of_the_way_to_the_middle_of_its_tuft() {
        let off = Vec3::new(0.0, 0.05, 0.02);
        let to = Vec3::new(0.05, 0.03, 0.0);
        let wet = |wet, pressed| Touch {
            pressed,
            wet,
            away: Vec3::ZERO,
        };
        for (much, share) in [(0.0, 0.0), (0.5, 0.35), (1.0, 0.7)] {
            let moved = wet(much, 0.0).moves(off, Vec3::Y, to);
            assert!(
                moved.distance(off.lerp(to, share)) < 1e-6,
                "{much}: {moved}"
            );
        }
        let [soaked, dry] = [1.0, 0.0].map(|much| wet(much, 1.0).moves(off, Vec3::Y, to));
        assert!(soaked.distance(dry) < 1e-6);
    }
}
