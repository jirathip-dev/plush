use std::collections::{BTreeMap, BTreeSet};

use loom_render::{Coat, Skin, Spot, Touchable, Vec3, Vertex};

use super::limb::Limb;
use super::probe::{Met, across, beside, met, nearest};
use super::{Place, Probe, Sewn};
use crate::count::{index, slot};
use crate::form::joints::Frames;
use crate::needle::goods::{Goods, SewnMesh};

/// A toy's whole skin as it is drawn, clothes, shoes and props too, and the named places on it. Made once from a finished toy, for loom to find where it touches anything in any pose.
#[derive(Clone, Debug)]
pub struct Surface {
    vertices: Vec<Vertex>,
    skins: Vec<Skin>,
    indices: Vec<u32>,
    fibres: Option<(Coat, Vec<f32>)>,
    rest: Frames,
    held: Vec<bool>,
    named: BTreeMap<String, Named>,
}

const GROWS: f32 = 0.05;

type Bits = [u32; 3];

#[derive(Clone, Copy, Debug)]
struct Named {
    spot: Spot,
    at: Vec3,
    limb: Limb,
}

impl Named {
    fn new(triangle: u32, share: [f32; 2], at: Vec3, limb: Limb) -> Self {
        let spot = Spot {
            triangle,
            share: share.map(f64::from),
            out: Vec3::ZERO,
        };
        Self { spot, at, limb }
    }
}

impl Sewn {
    /// The toy's skin for touching, as drawn close by or far away, with every [`Place`] that this toy has.
    #[must_use]
    pub fn surface(&self, near: bool) -> Surface {
        let meshes = self.meshes(near);
        let mut props = Goods::default();
        for prop in &self.props {
            prop.sew(&self.doll, &mut props, near);
        }
        let bits = |vertex: &Vertex| vertex.at.map(f32::to_bits);
        let props = props.by.values().flat_map(|mesh| &mesh.vertices);
        let props: BTreeSet<Bits> = props.map(bits).collect();
        let mut whole = Surface {
            vertices: Vec::new(),
            skins: Vec::new(),
            indices: Vec::new(),
            fibres: fibres(meshes),
            rest: self.doll.rest.clone(),
            held: Vec::new(),
            named: BTreeMap::new(),
        };
        for mesh in meshes {
            let first = index(whole.vertices.len());
            whole.vertices.extend(&mesh.vertices);
            let held = mesh.vertices.iter();
            whole
                .held
                .extend(held.map(|own| props.contains(&bits(own))));
            whole.skins.extend(&mesh.skins);
            whole.indices.extend(mesh.indices.iter().map(|i| i + first));
        }
        joined(&mut whole.vertices, &whole.skins);
        let known = Place::probes(&self.doll).filter_map(|(place, probe, most)| {
            let limb = probe.limb();
            let on = |limb| {
                let ahead = whole.ahead(&probe, limb, most.unwrap_or(f32::INFINITY));
                ahead.or_else(|| whole.beside(&probe, limb, most.is_some()))
            };
            let found = on(limb).or_else(|| on(limb.under()));
            Some((place.name().to_owned(), found?))
        });
        whole.named = known.collect();
        whole
    }
}

impl Surface {
    /// The surface with the host's own place too: the outermost skin along `probe`, on a shoe, a patch or any other part. A `probe` that meets none names nothing, and of two places with one name the later stays.
    #[must_use]
    pub fn marked(mut self, name: impl Into<String>, probe: Probe) -> Self {
        let name = name.into();
        match self.ahead(&probe, probe.limb(), f32::INFINITY) {
            Some(found) => self.named.insert(name, found),
            None => self.named.remove(&name),
        };
        self
    }

    /// Where `name` is on this surface. `None` if the toy has no such part.
    #[must_use]
    pub fn named(&self, name: impl AsRef<str>) -> Option<Spot> {
        self.named.get(name.as_ref()).map(|named| named.spot)
    }

    /// Every named place this toy has, in the order of their names.
    pub fn names(&self) -> impl Iterator<Item = (&str, Spot)> {
        let all = self.named.iter();
        all.map(|(name, named)| (name.as_str(), named.spot))
    }

    /// The whole of it for loom's `touch`. Keep it: a pose of it, by the palette the toy is drawn with, is all that a frame costs.
    #[must_use]
    pub fn touchable(&self) -> Touchable {
        self.part(&vec![true; self.indices.len() / 3])
    }

    /// Only the skin with any of it within `radius` metres of a named place on the toy at rest, and of the same limb: a nose, a palm, the toe of one shoe. A skirt or cape that hangs is the body's, and what a [`crate::Prop`] adds is left out. Its spots are those of the whole surface. The place itself is in it, however small the `radius`; `None` for one that is not over 0.
    #[must_use]
    pub fn around(&self, name: impl AsRef<str>, radius: f32) -> Option<Touchable> {
        let Named { at, limb, spot } = *self.named.get(name.as_ref())?;
        let close = |(triangle, tri): (u32, &[u32; 3])| {
            let near = || nearest(self.corners(tri), at).0 <= radius;
            triangle == spot.triangle || (self.is_own(tri, limb) && near())
        };
        let (tris, _) = self.indices.as_chunks::<3>();
        let kept: Vec<bool> = (0_u32..).zip(tris).map(close).collect();
        (radius > 0.0).then(|| self.part(&kept))
    }

    fn at(&self, corner: u32) -> Vec3 {
        let vertex = self.vertices.get(slot(corner));
        vertex.map_or(Vec3::NAN, |vertex| vertex.at.into())
    }

    fn corners(&self, tri: &[u32; 3]) -> [Vec3; 3] {
        tri.map(|corner| self.at(corner))
    }

    fn is_of(&self, tri: &[u32; 3], limb: Limb) -> bool {
        let pulls = tri
            .iter()
            .filter_map(|corner| self.skins.get(slot(*corner)));
        let pulls = pulls.flat_map(|skin| skin.joints.into_iter().zip(skin.weights));
        let own = pulls.filter(|(joint, _)| limb.has(usize::from(*joint)));
        own.map(|(_, weight)| weight).sum::<f32>() > 1.5
    }

    fn is_own(&self, tri: &[u32; 3], limb: Limb) -> bool {
        let held = |corner: &u32| self.held.get(slot(*corner)) == Some(&true);
        self.is_of(tri, limb) && !tri.iter().all(held)
    }

    fn own(&self, limb: Limb) -> impl Iterator<Item = (u32, [Vec3; 3])> {
        let (tris, _) = self.indices.as_chunks::<3>();
        let own = (0_u32..).zip(tris);
        let own = own.filter(move |(_, tri)| self.is_own(tri, limb));
        own.map(|(triangle, tri)| (triangle, self.corners(tri)))
    }

    fn find(&self, limb: Limb, on: impl Fn([Vec3; 3]) -> Option<Met>) -> Option<Named> {
        let all = self.own(limb).filter_map(|(triangle, corners)| {
            let (score, share) = on(corners)?;
            Some((triangle, score, share, corners))
        });
        let best = all.max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)));
        let (triangle, _, share, corners) = best?;
        Some(Named::new(triangle, share, across(corners, share), limb))
    }

    fn ahead(&self, probe: &Probe, limb: Limb, most: f32) -> Option<Named> {
        let ray = probe.ray(&self.rest)?;
        self.find(limb, |tri| met(tri, ray).filter(|(far, _)| *far <= most))
    }

    fn beside(&self, probe: &Probe, limb: Limb, tip: bool) -> Option<Named> {
        let ray = probe.ray(&self.rest)?;
        self.find(limb, |tri| {
            let (off, share) = beside(tri, ray, tip)?;
            Some((-off, share))
        })
    }

    fn part(&self, kept: &[bool]) -> Touchable {
        let mut moved = vec![None; self.vertices.len()];
        let (mut vertices, mut skins, mut grown) = (Vec::new(), Vec::new(), Vec::new());
        let (tris, _) = self.indices.as_chunks::<3>();
        for (tri, _) in tris.iter().zip(kept).filter(|(_, keep)| **keep) {
            for corner in tri.map(slot) {
                if let Some(place @ None) = moved.get_mut(corner) {
                    *place = Some(index(vertices.len()));
                    vertices.extend(self.vertices.get(corner));
                    skins.extend(self.skins.get(corner));
                    let fur = self.fibres.as_ref().and_then(|(_, fur)| fur.get(corner));
                    grown.push(fur.copied().unwrap_or(0.0));
                }
            }
        }
        let place = |corner: &u32| moved.get(slot(*corner)).copied().flatten();
        let own = |(tri, keep): (&[u32; 3], &bool)| {
            tri.map(|corner| place(&corner).filter(|_| *keep).unwrap_or(u32::MAX))
        };
        let indices: Vec<u32> = tris.iter().zip(kept).flat_map(own).collect();
        let skin = Touchable::skinned(&vertices, &skins, &indices);
        let there = |spot: &Spot| kept.get(slot(spot.triangle)) == Some(&true);
        let skin = skin.with_names(self.names().filter(|(_, spot)| there(spot)));
        match &self.fibres {
            Some((coat, _)) if grown.iter().any(|fur| *fur >= GROWS) => {
                skin.with_coat(coat, &grown)
            }
            _ => skin,
        }
    }
}

fn joined(vertices: &mut [Vertex], skins: &[Skin]) {
    let mut known: BTreeMap<Bits, (Skin, Vec3)> = BTreeMap::new();
    for (vertex, skin) in vertices.iter_mut().zip(skins) {
        let normal = Vec3::from(vertex.normal);
        while let Some((own, sum)) = known.get_mut(&vertex.at.map(f32::to_bits)) {
            if own == skin {
                *sum += normal;
                break;
            }
            vertex.at = vertex.at.map(f32::next_up);
        }
        let place = vertex.at.map(f32::to_bits);
        known.entry(place).or_insert((*skin, normal));
    }
    for vertex in vertices {
        if let Some((_, sum)) = known.get(&vertex.at.map(f32::to_bits)) {
            let own = Vec3::from(vertex.normal);
            vertex.normal = sum.normalize_or(own).to_array();
        }
    }
}

fn fibres(meshes: &[SewnMesh]) -> Option<(Coat, Vec<f32>)> {
    let tall = |mesh: &SewnMesh| {
        let grown = mesh.coat.as_ref().filter(|(_, roots)| !roots.is_empty());
        grown.map_or(0.0, |(coat, _)| coat.tall())
    };
    let coats = meshes.iter().filter(|mesh| tall(mesh) > 0.0);
    let longest = coats.max_by(|a, b| tall(a).total_cmp(&tall(b)))?;
    let (coat, _) = longest.coat.as_ref()?;
    let grown = meshes.iter().flat_map(|mesh| {
        let share = tall(mesh) / tall(longest);
        mesh.fur.iter().map(move |fur| fur * share)
    });
    Some((*coat, grown.collect()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pattern::Build;
    use crate::stuff::Fabric;

    #[test]
    fn fibres_count_from_the_height_that_loom_grows_them() {
        let whole = Sewn::new(&Build::default().pattern(Fabric::SHAGGY.dyed([0.5; 3])));
        let whole = whole.surface(true);
        let coat = whole.fibres.as_ref().map(|(coat, _)| coat);
        let grown = |tall: f32| {
            let mask = vec![tall; whole.vertices.len()];
            coat.map(|coat| coat.roots(&whole.vertices, &whole.indices, &mask).len())
        };
        assert!(grown(GROWS) > Some(0));
        assert_eq!(grown(GROWS.next_down()), Some(0));
    }

    #[test]
    fn what_moves_apart_never_shares_a_place() {
        let toy = Sewn::new(&Build::default().pattern(Fabric::VELVET.dyed([0.5; 3])));
        let shared = |vertices: &[Vertex], skins: &[Skin]| {
            let mut known = BTreeMap::new();
            let all = vertices.iter().zip(skins);
            all.filter(|(vertex, skin)| {
                let own = known.entry(vertex.at.map(f32::to_bits)).or_insert(**skin);
                own != *skin
            })
            .count()
        };
        let drawn = toy.meshes(true).iter();
        let lids: usize = drawn.map(|mesh| shared(&mesh.vertices, &mesh.skins)).sum();
        assert!(lids > 0, "no lids meet, so this looks at nothing");
        let whole = toy.surface(true);
        assert_eq!(shared(&whole.vertices, &whole.skins), 0);
        let drawn = toy.meshes(true).iter().flat_map(|mesh| &mesh.vertices);
        for (own, drawn) in whole.vertices.iter().zip(drawn) {
            let off = Vec3::from(own.at).distance(Vec3::from(drawn.at));
            assert!(off < 1e-6, "{off} off the drawn skin");
        }
    }
}
