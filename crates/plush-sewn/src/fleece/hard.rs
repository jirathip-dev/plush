use loom_render::Vec3;

const HEAP: usize = 24;

#[derive(Clone, Debug, PartialEq)]
struct Heap {
    middle: Vec3,
    round: f32,
    tris: Vec<[Vec3; 3]>,
}

/// The hard parts sewn on a skin, such as eyes, buttons and a nose, that its fibres keep clear of.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hard {
    heaps: Vec<Heap>,
}

fn heap(tris: &[[Vec3; 3]]) -> Heap {
    let corners = || tris.iter().flatten();
    let low = corners().fold(Vec3::MAX, |low, at| low.min(*at));
    let high = corners().fold(Vec3::MIN, |high, at| high.max(*at));
    let middle = (low + high) * 0.5;
    let round = corners().fold(0.0_f32, |round, at| round.max(at.distance(middle)));
    Heap {
        middle,
        round,
        tris: tris.to_vec(),
    }
}

fn to_edge(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let along = b - a;
    let t = (p - a).dot(along) / along.length_squared().max(f32::MIN_POSITIVE);
    p.distance(a + along * t.clamp(0.0, 1.0))
}

fn to_triangle(p: Vec3, [a, b, c]: [Vec3; 3]) -> f32 {
    let face = (b - a).cross(c - a);
    let edges = [(a, b), (b, c), (c, a)];
    let over = |(from, to): (Vec3, Vec3)| (to - from).cross(p - from).dot(face) >= 0.0;
    if face.length_squared() > 0.0 && edges.into_iter().all(over) {
        return (p - a).dot(face.normalize_or_zero()).abs();
    }
    let far = edges.into_iter().map(|(from, to)| to_edge(p, from, to));
    far.fold(f32::MAX, f32::min)
}

impl Hard {
    /// Takes the parts' triangles, those of one part together.
    #[must_use]
    pub fn new(tris: &[[Vec3; 3]]) -> Self {
        Self {
            heaps: tris.chunks(HEAP).map(heap).collect(),
        }
    }

    /// How far `p` is from the nearest part, `most` at the most.
    #[must_use]
    pub fn off(&self, p: Vec3, most: f32) -> f32 {
        self.heaps.iter().fold(most, |near, heap| {
            if p.distance(heap.middle) - heap.round >= near {
                return near;
            }
            let far = heap.tris.iter().map(|tri| to_triangle(p, *tri));
            far.fold(near, f32::min)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_measures_to_faces_edges_and_corners() {
        let hard = Hard::new(&[[Vec3::ZERO, Vec3::X, Vec3::Y]]);
        let near = |p: Vec3, far: f32| (hard.off(p, 9.0) - far).abs() < 1e-5;
        assert!(near(Vec3::new(0.2, 0.2, -0.5), 0.5));
        assert!(near(Vec3::new(0.5, -2.0, 0.0), 2.0));
        assert!(near(Vec3::new(4.0, 0.0, 4.0), 5.0));
        assert!((hard.off(Vec3::Z * 7.0, 3.0) - 3.0).abs() < 1e-6);
        assert!((Hard::default().off(Vec3::ZERO, 2.0) - 2.0).abs() < 1e-6);
    }
}
