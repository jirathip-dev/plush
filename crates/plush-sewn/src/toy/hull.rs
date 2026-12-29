use std::collections::BTreeMap;

use loom_render::{Mat4, Vec3};

use crate::count::float;
use crate::needle::goods::SewnMesh;

pub(super) const ANCHORS: usize = 16;

#[derive(Clone, Debug, Default)]
pub(super) struct Hull {
    boxes: BTreeMap<u8, [Vec3; 2]>,
}

impl Hull {
    pub(super) fn new(mesh: &SewnMesh) -> Self {
        let mut boxes = BTreeMap::new();
        for (vertex, skin) in mesh.vertices.iter().zip(&mesh.skins) {
            let at = Vec3::from(vertex.at);
            let pulls = skin.joints.into_iter().zip(skin.weights);
            for (joint, _) in pulls.filter(|(_, share)| *share > 0.0) {
                let [low, high] = boxes.entry(joint).or_insert([at; 2]);
                (*low, *high) = (low.min(at), high.max(at));
            }
        }
        Self { boxes }
    }

    pub(super) fn anchors(&self, palette: &[Mat4], joints: &[Mat4]) -> [Mat4; ANCHORS] {
        let size = |joint: &Mat4| joint.determinant().abs().cbrt();
        let own = |joint: &u8| palette.get(usize::from(*joint)).copied();
        let whole = self
            .boxes
            .keys()
            .map(|joint| own(joint).unwrap_or_default());
        let mean = whole.map(|joint| size(&joint)).sum::<f32>() / float(self.boxes.len().max(1));
        let sum = joints.iter().map(size).sum::<f32>();
        let left = (mean * float(joints.len() + ANCHORS) - sum) / float(ANCHORS);
        let corners = self.boxes.iter().flat_map(|(joint, [low, high])| {
            let own = own(joint).unwrap_or_default();
            let sides = [low, high];
            let all = sides.into_iter().flat_map(move |x| {
                let up = sides.into_iter();
                up.flat_map(move |y| sides.map(|z| Vec3::new(x.x, y.y, z.z)))
            });
            all.map(move |at| own.transform_point3(at))
                .collect::<Vec<_>>()
        });
        let start = [Vec3::INFINITY, Vec3::NEG_INFINITY];
        let [low, high] = corners.fold(start, |[low, high], at| [low.min(at), high.max(at)]);
        let size = Mat4::from_scale(Vec3::splat(left.max(0.0)));
        std::array::from_fn(|i| Mat4::from_translation(if i == 0 { low } else { high }) * size)
    }
}
