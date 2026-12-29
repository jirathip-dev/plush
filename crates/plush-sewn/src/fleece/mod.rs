mod film;
mod hard;
mod lay;
mod reach;
mod strand;
mod tuft;

use loom_render::{Coat, Root, Vec3, Vertex};

pub use film::{Fibres, MOST_FIBRES, TooMany};
pub use hard::Hard;
pub(crate) use lay::Lay;
use strand::Place;

use crate::count::{index, slot, whole};
use crate::stuff::{Fabric, Wool};

/// How many points make one of a film's fibres, root first.
pub const POINTS: usize = 15;

const LEAST: f32 = 0.05;
const NAP: f32 = 0.25;

/// A skin in the rest pose, for fibres to grow on.
#[derive(Clone, Copy, Debug)]
pub struct Pelt<'a> {
    pub vertices: &'a [Vertex],
    pub indices: &'a [u32],
    /// How long the fibres grow at each vertex, 0 bare to 1 full.
    pub fur: &'a [f32],
    /// What is sewn on the skin. A fabric keeps its fibres off it as its `clear` says.
    pub hard: &'a Hard,
    /// The toy's size, 1 for one about a metre and a half tall.
    pub unit: f32,
}

fn corner(vertices: &[Vertex], corner: u32) -> Option<(Vec3, Vec3)> {
    let vertex = vertices.get(slot(corner))?;
    Some((vertex.at.into(), vertex.normal.into()))
}

impl Pelt<'_> {
    /// The app level: the live coat of a fabric that has one, close by or far away.
    #[must_use]
    pub fn coat(&self, fabric: Fabric, near: bool) -> Option<(Coat, Vec<Root>)> {
        let coat = fabric.coat(self.unit, near)?;
        let mut roots = coat.roots(self.vertices, self.indices, self.fur);
        if let Some(wool) = fabric.weave().wool {
            let wool = wool.sized(self.unit)?;
            for (i, root) in roots.iter_mut().enumerate() {
                undercoat(&wool, index(i), root);
            }
        }
        if let Some((reach, clear)) = self.held(fabric, &coat) {
            roots.retain_mut(|root| self.trimmed(root, reach, clear));
            for (root, number) in roots.iter_mut().zip(0..) {
                root.number = number;
            }
        }
        Some((coat, roots))
    }

    pub(crate) fn lengths(&self, fabric: Fabric, coat: &Coat) -> Vec<f32> {
        let Some((reach, clear)) = self.held(fabric, coat) else {
            return self.fur.to_vec();
        };
        let own = self.vertices.iter().zip(self.fur);
        own.map(|(vertex, fur)| fur * self.left(vertex.at.into(), *fur, reach, clear))
            .collect()
    }

    fn held(&self, fabric: Fabric, coat: &Coat) -> Option<([f32; 2], f32)> {
        let clear = fabric.weave().pile?.clear * self.unit;
        (clear > 0.0).then(|| ([coat.length * reach::reach(coat), coat.width], clear))
    }

    fn corner(&self, corner: u32) -> Option<(Vec3, Vec3)> {
        self::corner(self.vertices, corner)
    }

    fn area(&self) -> f32 {
        let (triangles, _) = self.indices.as_chunks::<3>();
        let grows = |corner: u32| self.fur.get(slot(corner)).is_none_or(|fur| *fur >= LEAST);
        let furred = triangles.iter().filter(|tri| tri.iter().any(|i| grows(*i)));
        let sizes = furred.filter_map(|&[a, b, c]| {
            let [a, b, c] = [self.corner(a)?.0, self.corner(b)?.0, self.corner(c)?.0];
            Some((b - a).cross(c - a).length() * 0.5)
        });
        sizes.filter(|size| size.is_normal()).sum()
    }

    fn place(&self, root: &Root) -> Option<Place> {
        let [first, second, third] = root.corners.map(|corner| self.corner(corner));
        let corners = [first?, second?, third?];
        let [second, third] = root.share;
        let shares = [1.0 - second - third, second, third];
        let over = |of: fn(&(Vec3, Vec3)) -> Vec3| -> Vec3 {
            let parts = corners.iter().zip(shares);
            parts.map(|(corner, share)| of(corner) * share).sum()
        };
        let [red, green, blue, _] = root.colour.map(|c| f32::from(c) / 255.0);
        Some(Place {
            at: over(|corner| corner.0),
            normal: over(|corner| corner.1).normalize_or(Vec3::Y),
            colour: Vec3::new(red, green, blue),
            length: root.length,
        })
    }

    fn share(&self, root: Vec3, [long, round]: [f32; 2], clear: f32) -> f32 {
        let far = self.hard.off(root, (clear + round).max(long / NAP));
        let share = (far * NAP / long).max((far - clear) / round);
        share.clamp(0.0, 1.0)
    }

    fn left(&self, at: Vec3, length: f32, [long, wide]: [f32; 2], clear: f32) -> f32 {
        self.share(at, [long, long + wide].map(|far| far * length), clear)
    }

    fn trimmed(&self, root: &mut Root, reach: [f32; 2], clear: f32) -> bool {
        let Some(place) = self.place(root) else {
            return false;
        };
        root.length *= self.left(place.at, root.length, reach, clear);
        root.length >= LEAST
    }
}

fn undercoat(wool: &Wool, index: u32, root: &mut Root) {
    let [felted, short] = wool.under;
    if tuft::hash([index, wool.seed, 0], 51).x >= felted {
        return;
    }
    root.length = (root.length * (0.15 + short / wool.length)).clamp(LEAST, 1.0);
    let [r, g, b, clear] = root.colour;
    let dyed = wool.tinted(Vec3::from([r, g, b].map(f32::from)) / 255.0);
    let [r, g, b] = (dyed * 255.0 + 0.5)
        .to_array()
        .map(|c| u8::try_from(whole(c, 255)).unwrap_or(u8::MAX));
    root.colour = [r, g, b, clear];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_coat_kept_off_a_hard_part_counts_the_fibres_that_are_left() {
        let corner = |x, z| Vertex {
            at: [x, 0.0, z],
            normal: [0.0, 1.0, 0.0],
            uv: [0.0; 2],
            colour: [255; 4],
        };
        let vertices = [corner(0.0, 0.0), corner(0.0, 1.0), corner(1.0, 0.0)];
        let [a, b, c] = vertices.map(|vertex| Vec3::from(vertex.at));
        let grown = |hard: &Hard| {
            let pelt = Pelt {
                vertices: &vertices,
                indices: &[0, 1, 2],
                fur: &[1.0; 3],
                hard,
                unit: 1.0,
            };
            let coat = pelt.coat(Fabric::LAMBSWOOL, true);
            coat.map_or_else(Vec::new, |(_, roots)| roots)
        };
        let whole = grown(&Hard::default()).len();
        let left = grown(&Hard::new(&[[a, b.lerp(c, 0.5), c]]));
        assert!(!left.is_empty() && left.len() < whole, "{}", left.len());
        assert!(left.iter().zip(0..).all(|(root, own)| root.number == own));
    }

    #[test]
    fn a_touched_pile_is_never_shorter_farther_off() {
        let steps = (0..=150_u8).map(|step| f32::from(step) * 0.001);
        let vertices: Vec<Vertex> = steps
            .map(|z| Vertex {
                at: [0.0, 0.0, z],
                normal: [0.0, 1.0, 0.0],
                uv: [0.0; 2],
                colour: [255; 4],
            })
            .collect();
        let hard = Hard::new(&[[Vec3::ZERO, Vec3::X, Vec3::Y]]);
        for grown in [0.0, 0.3, 1.0] {
            let pelt = Pelt {
                vertices: &vertices,
                indices: &[],
                fur: &vec![grown; vertices.len()],
                hard: &hard,
                unit: 1.0,
            };
            for fabric in [Fabric::LAMBSWOOL, Fabric::BOILED] {
                let coat = fabric.coat(1.0, true).unwrap_or_default();
                let long = pelt.lengths(fabric, &coat);
                assert!(long.is_sorted(), "{long:?}");
                let ends = [long.first(), long.last()];
                assert_eq!(ends, [Some(&0.0), Some(&grown)]);
            }
        }
    }
}
