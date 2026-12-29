use std::collections::BTreeMap;

use loom_render::{Coat, Mat4, Root, Skin, Vec3, Vertex};

use super::dent::{Dent, Grip};
use super::hull::ANCHORS;
use crate::count::{cell, index, slot};
use crate::needle::goods::SewnMesh;

const MOST: usize = 256 - ANCHORS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Pull {
    Joint(u8),
    Stiff(usize, [u8; 4], [u32; 4]),
    Soft(u32),
}

#[derive(Clone, Debug, Default)]
pub(super) struct Cut {
    pub(super) vertices: Vec<Vertex>,
    pub(super) skins: Vec<Skin>,
    pub(super) indices: Vec<u32>,
    pub(super) coat: Option<(Coat, Vec<Root>)>,
    pulls: Vec<Pull>,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Cloth<'a> {
    pub(super) mesh: &'a SewnMesh,
    pub(super) grips: &'a [Grip],
    pub(super) moves: &'a [bool],
}

#[derive(Default)]
struct Cutter {
    own: Cut,
    vertices: BTreeMap<u32, u32>,
    pulls: BTreeMap<Pull, u8>,
}

fn near(at: Vec3, grain: f32) -> u64 {
    let spread = |axis: f32| {
        let own = i64::from(cell((axis / grain).floor())).clamp(-512, 511) + 512;
        let own = u64::try_from(own).unwrap_or(0);
        (0..10_u32)
            .map(|bit| (own >> bit & 1) << (3 * bit))
            .sum::<u64>()
    };
    let [x, y, z] = at.to_array().map(spread);
    x | y << 1 | z << 2
}

impl Cloth<'_> {
    fn moves(&self, corner: u32) -> bool {
        self.moves.get(slot(corner)) == Some(&true)
    }

    fn pulls(&self, corner: u32) -> Vec<Pull> {
        let skin = self.mesh.skins.get(slot(corner)).copied();
        let skin = skin.unwrap_or_default();
        if !self.moves(corner) {
            let pulls = skin.joints.into_iter().zip(skin.weights);
            let pulls = pulls.filter(|(_, share)| *share > 0.0);
            return pulls.map(|(joint, _)| Pull::Joint(joint)).collect();
        }
        match self.mesh.parts.get(slot(corner)) {
            Some(&part) if part > 0 => {
                let weights = skin.weights.map(f32::to_bits);
                vec![Pull::Stiff(slot(part - 1), skin.joints, weights)]
            }
            _ => vec![Pull::Soft(corner)],
        }
    }

    pub(super) fn cut(&self, grain: f32) -> Vec<Cut> {
        if !self.moves.iter().any(|moves| *moves) {
            return Vec::new();
        }
        let (tris, _) = self.mesh.indices.as_chunks::<3>();
        let at = |corner: u32| {
            let vertex = self.mesh.vertices.get(slot(corner));
            vertex.map_or(Vec3::ZERO, |vertex| vertex.at.into())
        };
        let mut order: Vec<_> = tris.iter().enumerate().collect();
        order.sort_by_cached_key(|(i, tri)| {
            let still = !tri.iter().any(|corner| self.moves(*corner));
            let middle = tri.iter().map(|corner| at(*corner)).sum::<Vec3>() / 3.0;
            (still, near(middle, grain), *i)
        });
        let mut cuts: Vec<Cutter> = vec![Cutter::default()];
        let mut place = BTreeMap::new();
        for (_, tri) in order {
            let pulls = tri.map(|corner| self.pulls(corner));
            if cuts.last().is_none_or(|cut| !cut.has_room(&pulls)) {
                cuts.push(Cutter::default());
            }
            place.insert(sorted(*tri), cuts.len() - 1);
            if let Some(cut) = cuts.last_mut() {
                cut.add(self.mesh, *tri, &pulls);
            }
        }
        self.share_out(&mut cuts, &place);
        cuts.into_iter().map(|cut| cut.own).collect()
    }

    fn share_out(&self, cuts: &mut [Cutter], place: &BTreeMap<[u32; 3], usize>) {
        let Some((coat, roots)) = &self.mesh.coat else {
            return;
        };
        for root in roots {
            let own = place.get(&sorted(root.corners));
            let Some(cut) = own.and_then(|own| cuts.get_mut(*own)) else {
                continue;
            };
            let to = |corner: u32| cut.vertices.get(&corner).copied();
            let corners = root.corners.map(|corner| to(corner).unwrap_or(0));
            let (_, own) = cut.own.coat.get_or_insert_with(|| (*coat, Vec::new()));
            own.push(Root { corners, ..*root });
        }
    }
}

fn sorted(mut tri: [u32; 3]) -> [u32; 3] {
    tri.sort_unstable();
    tri
}

impl Cutter {
    fn has_room(&self, pulls: &[Vec<Pull>; 3]) -> bool {
        let new = pulls.iter().flatten();
        let new = new.filter(|pull| !self.pulls.contains_key(pull)).count();
        self.pulls.len() + new <= MOST
    }

    fn add(&mut self, mesh: &SewnMesh, tri: [u32; 3], pulls: &[Vec<Pull>; 3]) {
        for (corner, pulls) in tri.into_iter().zip(pulls) {
            let own = match self.vertices.get(&corner) {
                Some(own) => *own,
                None => self.vertex(mesh, corner, pulls),
            };
            self.own.indices.push(own);
        }
    }

    fn vertex(&mut self, mesh: &SewnMesh, corner: u32, pulls: &[Pull]) -> u32 {
        let mut skin = Skin {
            joints: [0; 4],
            weights: [0.0; 4],
        };
        let old = mesh.skins.get(slot(corner)).copied().unwrap_or_default();
        let weights = old.weights.into_iter().filter(|share| *share > 0.0);
        let alone = !matches!(pulls.first(), Some(Pull::Joint(_)));
        let slots = skin.joints.iter_mut().zip(&mut skin.weights);
        for ((joint, weight), (pull, share)) in slots.zip(pulls.iter().zip(weights)) {
            let new = u8::try_from(self.own.pulls.len()).unwrap_or(0);
            *joint = *self.pulls.entry(*pull).or_insert_with(|| {
                self.own.pulls.push(*pull);
                new
            });
            *weight = if alone { 1.0 } else { share };
        }
        let new = index(self.own.vertices.len());
        self.own.vertices.extend(mesh.vertices.get(slot(corner)));
        self.own.skins.push(skin);
        self.vertices.insert(corner, new);
        new
    }
}

impl Cut {
    pub(super) fn joints(&self) -> usize {
        self.pulls.len()
    }

    pub(super) fn palette(&self, cloth: Cloth, dent: &Dent, palette: &[Mat4]) -> Vec<Mat4> {
        let own = |pull: &Pull| match *pull {
            Pull::Joint(joint) => {
                let own = palette.get(usize::from(joint));
                own.copied().unwrap_or(Mat4::IDENTITY)
            }
            Pull::Stiff(part, joints, weights) => {
                let weights = weights.map(f32::from_bits);
                dent.stiff(part, &Skin { joints, weights }, palette)
            }
            Pull::Soft(corner) => cloth.soft(corner, dent, palette),
        };
        self.pulls.iter().map(own).collect()
    }
}

impl Cloth<'_> {
    fn soft(&self, corner: u32, dent: &Dent, palette: &[Mat4]) -> Mat4 {
        let corner = slot(corner);
        let mesh = self.mesh;
        let own = mesh.vertices.get(corner).zip(mesh.skins.get(corner));
        own.zip(self.grips.get(corner))
            .map_or(Mat4::IDENTITY, |((vertex, skin), grip)| {
                dent.vertex(vertex, skin, grip, palette)
            })
    }

    pub(super) fn vertex(&self, corner: u32, dent: &Dent, palette: &[Mat4]) -> Mat4 {
        let skin = self.mesh.skins.get(slot(corner)).copied();
        match self.mesh.parts.get(slot(corner)) {
            Some(&part) if part > 0 => {
                dent.stiff(slot(part - 1), &skin.unwrap_or_default(), palette)
            }
            _ => self.soft(corner, dent, palette),
        }
    }
}

#[cfg(test)]
mod tests;
