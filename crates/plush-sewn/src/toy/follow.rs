use loom_render::{Mat4, Vec3, Vertex, Worn};
use plushspec::{PlushRigPose, SoftField, SoftFrame, SoftMotion};

use super::cut::{Cloth, Cut};
use super::dent::{Dent, Grip, close};
use super::hull::Hull;
use super::stiff::Stiff;
use super::{Sewn, worn};
use crate::count::slot;
use crate::fleece::{Fibres, Lay, TooMany};
use crate::needle::goods::SewnMesh;
use plush_loom::Look;

/// A toy made ready to follow one saved motion, close by or far away. Its frames are read alone, in any order.
#[derive(Clone, Debug)]
pub struct Follower {
    pub(super) near: bool,
    grain: f32,
    pub(super) cloths: Vec<Followed>,
    stiff: Vec<Stiff>,
}

#[derive(Clone, Debug)]
pub(super) struct Followed {
    grips: Vec<Grip>,
    moves: Vec<bool>,
    hull: Hull,
    pub(super) cuts: Vec<Cut>,
}

/// One frame of a motion on a posed toy, ready to draw.
#[derive(Clone, Debug)]
pub struct Bent {
    /// What [`Sewn::palette`] gives, with the ears and tail as late as the frame has them.
    pub palette: Vec<Mat4>,
    /// Where the fibres are pressed or wet, for every figure of the toy and for a film's fibres: what [`super::worn`] gives.
    pub worn: Vec<Worn>,
    dent: Option<Dent>,
    pub(super) cuts: Vec<Vec<Vec<Mat4>>>,
}

impl Sewn {
    /// Cuts the toy up so that it can follow every frame of `motion`.
    #[must_use]
    pub fn follower(&self, motion: &SoftMotion, near: bool) -> Follower {
        let grain = motion.grain;
        let places = motion.frames.iter().flat_map(|frame| &frame.moved);
        let places: Vec<_> = places.copied().collect();
        let ever = SoftField::new(grain, &places);
        let stirs = |at: Vec3| close(&ever, grain * 0.5, at);
        let dented = if ever.is_still() {
            &[]
        } else {
            self.meshes(near)
        };
        let stiff = Stiff::all(dented, &self.doll.field);
        let stirred = |part: &Stiff| part.seat.iter().any(|at| stirs(*at));
        let parts: Vec<bool> = stiff.iter().map(stirred).collect();
        let cloth = |mesh| Followed::new(mesh, &stiff, &parts, grain, &stirs);
        Follower {
            near,
            grain,
            cloths: dented.iter().map(cloth).collect(),
            stiff,
        }
    }
}

impl Followed {
    fn new(
        mesh: &SewnMesh,
        stiff: &[Stiff],
        stirred: &[bool],
        grain: f32,
        stirs: &impl Fn(Vec3) -> bool,
    ) -> Self {
        let part = |part: usize| stirred.get(part) == Some(&true);
        let mut own = Self {
            grips: Vec::new(),
            moves: Vec::new(),
            hull: Hull::new(mesh),
            cuts: Vec::new(),
        };
        for (vertex, number) in mesh.vertices.iter().zip(&mesh.parts) {
            let at = Vec3::from(vertex.at);
            if let Some(number) = number.checked_sub(1) {
                own.grips.push(Grip::new());
                own.moves.push(part(slot(number)));
            } else {
                let grip = Stiff::grip(stiff, at);
                let held = grip.iter().any(|(own, _)| part(*own));
                own.moves.push(held || stirs(at));
                own.grips.push(grip);
            }
        }
        own.cuts = own.cloth(mesh).cut(grain);
        own
    }

    fn joints(&self, mesh: &SewnMesh, dent: &Dent, palette: &[Mat4]) -> Vec<Vec<Mat4>> {
        let own = |cut: &Cut| {
            let mut joints = cut.palette(self.cloth(mesh), dent, palette);
            joints.extend(self.hull.anchors(palette, &joints));
            joints
        };
        self.cuts.iter().map(own).collect()
    }

    fn cloth<'a>(&'a self, mesh: &'a SewnMesh) -> Cloth<'a> {
        Cloth {
            mesh,
            grips: &self.grips,
            moves: &self.moves,
        }
    }
}

impl Follower {
    /// The toy in `pose` as `frame` has it. `toy` and the frame's motion are those that this was made of.
    #[must_use]
    pub fn bent(&self, toy: &Sewn, frame: &SoftFrame, pose: &PlushRigPose, look: &Look) -> Bent {
        let rounds = if self.near { 3 } else { 1 };
        let palette = toy.posed(pose, look, &frame.late, rounds);
        let field = SoftField::new(self.grain, &frame.moved);
        let dented = !field.is_still() && !self.cloths.is_empty();
        let dent = dented.then(|| Dent::new(field, self.grain, &self.stiff));
        let cuts = dent.as_ref().map(|dent| {
            let all = self.cloths.iter().zip(toy.meshes(self.near));
            let all = all.map(|(own, mesh)| own.joints(mesh, dent, &palette));
            all.collect()
        });
        Bent {
            worn: worn(&frame.marks),
            cuts: cuts.unwrap_or_default(),
            palette,
            dent,
        }
    }

    /// Every vertex of [`Sewn::meshes`] as `bent` has it, mesh after mesh: what [`super::Surface::touchable`] of the same toy, as close by, takes to touch things. A part of one ([`super::Surface::around`]) has fewer and takes none of it.
    #[must_use]
    pub fn vertices(&self, toy: &Sewn, bent: &Bent) -> Vec<Vertex> {
        let meshes = (0..).zip(toy.meshes(self.near));
        let own = |(i, mesh): (usize, &SewnMesh)| self.skin(i, mesh, bent);
        meshes.flat_map(own).collect()
    }

    /// As [`Sewn::fibres`], on the skin as `bent` has it: each fibre goes along with its root, flat where it is pressed and dark and drawn to its tuft where it is wet.
    pub fn fibres(&self, toy: &Sewn, bent: &Bent, share: f32) -> Result<Vec<Fibres>, TooMany> {
        let meshes = toy.meshes(self.near).iter().enumerate();
        let skins = meshes.map(|(i, mesh)| match mesh.fabric.weave().wool {
            Some(_) => self.skin(i, mesh, bent),
            None => Vec::new(),
        });
        let skins: Vec<Vec<Vertex>> = skins.collect();
        toy.film(self.near, share, |i| {
            let worn = &bent.worn;
            skins.get(i).map(|vertices| Lay { vertices, worn })
        })
    }

    pub(super) fn skin(&self, i: usize, mesh: &SewnMesh, bent: &Bent) -> Vec<Vertex> {
        let own = self.cloths.get(i).zip(bent.dent.as_ref());
        let cloth = own.map(|(own, dent)| (own.cloth(mesh), dent));
        let all = (0..).zip(mesh.vertices.iter().zip(&mesh.skins));
        let own = |(corner, (vertex, skin)): (u32, (&Vertex, _))| {
            let motion = match &cloth {
                Some((cloth, dent)) => cloth.vertex(corner, dent, &bent.palette),
                None => super::dent::bent(skin, |joint| {
                    let own = bent.palette.get(usize::from(joint));
                    own.copied().unwrap_or(Mat4::IDENTITY)
                }),
            };
            let out = Vec3::from(vertex.normal);
            let turned = motion.transform_vector3(out).normalize_or(out);
            Vertex {
                at: motion.transform_point3(vertex.at.into()).to_array(),
                normal: turned.to_array(),
                ..*vertex
            }
        };
        all.map(own).collect()
    }
}
