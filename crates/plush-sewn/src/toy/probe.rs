use loom_render::Vec3;

use super::limb::Limb;
use crate::count::mirrored;
use crate::form::joints::Frames;
use crate::pattern::Bone;

/// Where to look for a place on a finished toy: from `at` on `bone`, straight out along `way`, to the outermost skin of that limb, or of what is worn on it. Each ear is a limb of its own, apart from the head and from its twin. A skirt or cape that hangs is the body's; what [`crate::Prop`] adds is not met.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Probe {
    pub bone: Bone,
    /// A point under the skin, in the bone's own space as for a [`crate::pattern::Piece`]: metres, right of the middle.
    pub at: Vec3,
    pub way: Vec3,
    /// Whether it is the left twin: mirrored, and on the left bone of a pair.
    pub left: bool,
}

impl Probe {
    #[must_use]
    pub const fn new(bone: Bone, at: Vec3, way: Vec3) -> Self {
        Self {
            bone,
            at,
            way,
            left: false,
        }
    }

    /// The same place on the toy's left.
    #[must_use]
    pub const fn left(self) -> Self {
        Self { left: true, ..self }
    }

    pub(super) fn limb(&self) -> Limb {
        Limb::of(self.bone, !self.left)
    }

    pub(super) fn ray(&self, rest: &Frames) -> Option<[Vec3; 2]> {
        let frame = rest.bone(self.bone, true);
        let from = frame.transform_point3(self.at);
        let way = frame.transform_vector3(self.way).try_normalize()?;
        let ray = [from, way].map(|v| if self.left { mirrored(v) } else { v });
        ray.iter().all(|v| v.is_finite()).then_some(ray)
    }
}

const AHEAD: f32 = 0.5;

pub(super) type Met = (f32, [f32; 2]);

pub(super) fn met(corners: [Vec3; 3], [from, way]: [Vec3; 2]) -> Option<Met> {
    const EDGE: f32 = 1e-4;
    let [first, second, third] = corners;
    let (ab, ac) = (second - first, third - first);
    let across = way.cross(ac);
    let flat = ab.dot(across);
    let off = from - first;
    let aside = off.cross(ab);
    let [u, v] = [off.dot(across), way.dot(aside)].map(|share| share / flat);
    let within = u >= -EDGE && v >= -EDGE && u + v <= 1.0 + EDGE;
    let far = ac.dot(aside) / flat;
    let u = u.clamp(0.0, 1.0);
    (within && far.is_finite() && far >= 0.0).then(|| (far, [u, v.clamp(0.0, 1.0 - u)]))
}

pub(super) fn nearest(corners: [Vec3; 3], at: Vec3) -> Met {
    let [a, b, c] = corners;
    let up = (b - a).cross(c - a).normalize_or_zero();
    let over = [up, -up]
        .into_iter()
        .filter_map(|way| met(corners, [at, way]));
    let edge = |from: Vec3, to: Vec3| {
        let along = to - from;
        let share = (at - from).dot(along) / along.length_squared();
        let share = if share.is_finite() { share } else { 0.0 };
        let share = share.clamp(0.0, 1.0);
        (at.distance(from + along * share), share)
    };
    let ((ab, to_b), (bc, to_c), (ca, to_a)) = (edge(a, b), edge(b, c), edge(c, a));
    let edges = [
        (ab, [to_b, 0.0]),
        (bc, [1.0 - to_c, to_c]),
        (ca, [0.0, 1.0 - to_a]),
    ];
    let all = over.chain(edges);
    all.fold((f32::MAX, [0.0; 2]), |a, b| if b.0 < a.0 { b } else { a })
}

pub(super) fn beside(corners: [Vec3; 3], ray: [Vec3; 2], tip: bool) -> Option<Met> {
    if tip {
        Some(nearest(corners, ray[0]))
    } else {
        ahead_of(corners, ray)
    }
}

fn ahead_of(corners: [Vec3; 3], [from, way]: [Vec3; 2]) -> Option<Met> {
    let flat = corners.map(|corner| (corner - from).reject_from_normalized(way));
    let (off, share) = nearest(flat, Vec3::ZERO);
    let at = across(corners, share) - from;
    (at.dot(way) > AHEAD * off).then_some((off, share))
}

pub(super) fn across([a, b, c]: [Vec3; 3], [right, up]: [f32; 2]) -> Vec3 {
    a + (b - a) * right + (c - a) * up
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLOOR: [Vec3; 3] = [Vec3::ZERO, Vec3::X, Vec3::Z];

    #[test]
    fn a_triangle_is_met_ahead_on_its_edges_and_corners_and_nowhere_else() {
        let down = |x: f32, z: f32| met(FLOOR, [Vec3::new(x, 2.0, z), Vec3::NEG_Y]);
        assert_eq!(down(0.25, 0.5), Some((2.0, [0.25, 0.5])));
        assert_eq!(down(0.0, 0.0), Some((2.0, [0.0, 0.0])));
        assert_eq!(down(0.5, 0.5), Some((2.0, [0.5, 0.5])));
        assert_eq!(down(0.6, 0.6), None);
        assert_eq!(down(-0.1, 0.5), None);
        assert_eq!(met(FLOOR, [Vec3::Y, Vec3::Y]), None);
        assert_eq!(met(FLOOR, [Vec3::Y, Vec3::X]), None);
        assert_eq!(met([Vec3::ZERO; 3], [Vec3::Y, Vec3::NEG_Y]), None);
    }

    #[test]
    fn a_triangle_counts_as_ahead_by_how_far_it_is_aside_and_never_from_behind() {
        let from = |at: Vec3, way: Vec3| ahead_of(FLOOR, [at, way]);
        assert_eq!(
            from(Vec3::new(-3.0, 9.0, 0.0), Vec3::NEG_Y),
            Some((3.0, [0.0; 2]))
        );
        assert_eq!(
            from(Vec3::new(4.0, 1.6, 0.0), Vec3::NEG_Y),
            Some((3.0, [1.0, 0.0]))
        );
        assert_eq!(from(Vec3::new(-3.0, 9.0, 0.0), Vec3::Y), None);
        assert_eq!(from(Vec3::new(4.0, -0.5, 0.0), Vec3::NEG_Y), None);
        assert_eq!(from(Vec3::new(4.0, 1.4, 0.0), Vec3::NEG_Y), None);
    }

    #[test]
    fn a_triangle_is_as_far_off_as_its_nearest_point() {
        let from = |corners: [Vec3; 3], at: Vec3| {
            let (far, [right, up]) = nearest(corners, at);
            let [a, b, c] = corners;
            let on = a + (b - a) * right + (c - a) * up;
            assert!((on.distance(at) - far).abs() < 1e-6, "{far} to {on}");
            far
        };
        let floor = |x: f32, y: f32, z: f32| from(FLOOR, Vec3::new(x, y, z));
        for (far, right) in [
            (floor(0.25, 0.5, 0.25), 0.5),
            (floor(0.25, -0.5, 0.25), 0.5),
            (floor(0.5, 0.0, -2.0), 2.0),
            (floor(-2.0, 0.0, 0.5), 2.0),
            (floor(4.0, 4.0, 0.0), 5.0),
            (floor(1.0, 0.0, 1.0), 0.5_f32.sqrt()),
            (from([Vec3::X; 3], Vec3::ZERO), 1.0),
            (
                from([Vec3::ZERO, Vec3::X, Vec3::X], Vec3::ONE),
                2.0_f32.sqrt(),
            ),
        ] {
            assert!((far - right).abs() < 1e-6, "{far} is not {right}");
        }
    }
}
