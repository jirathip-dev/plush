mod dressed;
mod hems;
mod net;

use loom_render::{Skin, Vec3};
use plush_loom::Look;
use plushspec::PlushRigPose;

use super::Sewn;
use super::limb::Limb;
use super::sewing::beside;
use crate::cloth::{hidden, left_out};
use crate::count::{finite, index, slot};
use crate::doll::Doll;
use crate::form::weigh::Weigher;
use crate::needle::goods::Goods;
use dressed::Dressed;
use net::{Skinned, Tri};

const HEM: f32 = 0.05;

/// How a toy's clothes fit in one pose. Only skin that they are held to cover is judged: what is under cloth at rest and not near a hem, and a narrow gap between two garments.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fitted {
    /// The share of that skin which comes out through its cloth, 0 to 1.
    pub poking: f32,
    /// The share of that skin which can be seen with no cloth over it, 0 to 1.
    pub bare: f32,
    /// How much of the whole body that skin is, 0 to 1. At 0 nothing was judged, so the other two tell nothing.
    pub covered: f32,
}

/// A dressed toy made ready to tell how its clothes fit in any number of poses.
#[derive(Clone, Debug)]
pub struct Fitting<'a> {
    toy: &'a Sewn,
    dressed: Dressed,
}

impl Sewn {
    /// How the clothes fit in `pose`, close by. To ask for many poses, or to say how near a hem counts, keep a [`Sewn::fitting`].
    #[must_use]
    pub fn fit(&self, pose: &PlushRigPose) -> Fitted {
        self.fitting(HEM).fit(pose)
    }

    /// Makes the toy ready to be asked how its clothes fit. Skin within `hem` of a hem is left out, but for a gap between two garments, as a share of the toy's height along its skin: 0.05 is what [`Sewn::fit`] takes, and so does one that is not finite.
    #[must_use]
    pub fn fitting(&self, hem: f32) -> Fitting<'_> {
        let [skin, cut] = self.near.cells;
        let doll = &self.doll.stout(cut);
        let worn = 0..self.worn.len();
        let cuts = worn.map(|own| move || doll.cut_out(&self.worn, own, cut, true));
        let cuts: Vec<_> = cuts.collect();
        let (body, cuts) = beside(&cuts, || naked(doll, skin));
        let fit = doll.fit();
        let hidden = body.at.iter().map(|p| hidden(&self.worn, &fit, *p));
        let drawn = drawn(&body.tris, &hidden.collect::<Vec<_>>());
        let mut dressed = Dressed::new(body, drawn, self.tall);
        for (own, cut) in cuts.into_iter().enumerate() {
            dressed.wear(cut, own);
        }
        for (i, drape) in self.drapes.iter().enumerate() {
            let over = self.drapes.get(i + 1..).unwrap_or_default();
            dressed.wear(drape.weave(&self.doll, over, true), self.worn.len() + i);
        }
        Fitting {
            toy: self,
            dressed: dressed.ready(finite(hem, HEM).max(0.0)),
        }
    }
}

impl Dressed {
    fn wear(&mut self, goods: Goods, garment: usize) {
        for mesh in goods.by.into_values() {
            let first = index(self.cloth.at.len());
            let at = mesh.vertices.iter().map(|vertex| Vec3::from(vertex.at));
            self.cloth.at.extend(at);
            self.cloth.skins.extend(mesh.skins);
            let (tris, _) = mesh.indices.as_chunks::<3>();
            let tris = tris.iter().map(|tri| tri.map(|corner| corner + first));
            self.cloth.tris.extend(tris);
        }
        self.garments.resize(self.cloth.tris.len(), garment);
    }
}

fn drawn(tris: &[Tri], hidden: &[bool]) -> Vec<bool> {
    let mut drawn = vec![false; hidden.len()];
    for tri in tris.iter().filter(|tri| !left_out(hidden, **tri)) {
        for corner in tri {
            if let Some(own) = drawn.get_mut(slot(*corner)) {
                *own = true;
            }
        }
    }
    drawn
}

fn naked(doll: &Doll, cell: f32) -> Skinned {
    let mesh = doll.fine(cell);
    let weigher = Weigher::new(&doll.field, &doll.pattern);
    let (tris, _) = mesh.index.as_chunks::<3>();
    Skinned {
        skins: mesh.at.iter().map(|p| weigher.skin(*p)).collect(),
        tris: tris.to_vec(),
        at: mesh.at,
    }
}

impl Fitting<'_> {
    /// How the clothes fit in `pose`.
    #[must_use]
    pub fn fit(&self, pose: &PlushRigPose) -> Fitted {
        let palette = self.toy.palette(pose, &Look::default());
        self.dressed.fit(&palette)
    }

    /// Each corner of the bare body at rest, what pulls it, and whether the clothes cover it there. A host can ask with it whether one part of the body, such as the chest, is covered at all.
    pub fn at_rest(&self) -> impl Iterator<Item = (Vec3, Skin, bool)> {
        let body = &self.dressed.body;
        let corners = body.at.iter().zip(&body.skins);
        let all = corners.zip(self.dressed.at_rest());
        all.map(|((at, skin), covered)| (*at, *skin, covered))
    }
}

#[cfg(test)]
mod tests;
