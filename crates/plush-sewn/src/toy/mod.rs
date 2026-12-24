mod draw;
mod mount;
mod outfit;
mod walk;

pub use draw::Toy;
pub use outfit::Outfit;
pub use walk::{Stride, seated};

use std::collections::BTreeMap;

use loom_procgen::MeshData;
use loom_render::{Mat4, Vec3};
use plushspec::PlushRigPose;

use crate::cloth::{Drape, Garment, ROWS, columns};
use crate::count::{float, whole};
use crate::doll::{COARSE, Cover, Doll};
use crate::face::FACE;
use crate::form::joints::{BODY, Frames, joint};
use crate::hard::Prop;
use crate::needle::goods::{Goods, SewnMesh};
use crate::pattern::{Bone, Pattern};
use crate::stuff::{Fabric, Shine};
use plush_loom::Look;

/// A finished toy: skinned meshes for close by and for far away, and all it takes to pose them.
#[derive(Clone, Debug)]
pub struct Sewn {
    near: Vec<SewnMesh>,
    far: Vec<SewnMesh>,
    drapes: Vec<Drape>,
    unhung: Vec<Garment>,
    pub(crate) doll: Doll,
}

const MOST: usize = 256;
const NEAR: f32 = 25_000.0;
const REFITS: usize = 8;
const TUFTS: [usize; 2] = [11_000, 4_000];

struct Sewing<'a> {
    doll: &'a Doll,
    worn: &'a [Garment],
    drapes: &'a [Drape],
    props: &'a [Prop],
}

impl Sewing<'_> {
    fn body(&self, doll: &Doll, mesh: MeshData, near: bool, tufts: usize) -> (Goods, usize) {
        let fit = doll.fit();
        let hidden = |p: Vec3| {
            let covered = self.worn.iter().any(|g| g.covers(&fit, p));
            covered && !self.worn.iter().any(|g| g.keeps(&fit, p))
        };
        let fur = |p: Vec3| {
            let pressed = self.worn.iter().map(|g| g.pressed(&fit, p));
            let hung = self.drapes.iter().map(|drape| drape.pressed(p));
            pressed.chain(hung).fold(1.0, f32::min)
        };
        let flat = |p: Vec3| {
            let hung = self.drapes.iter().any(|drape| drape.shades(p));
            hung || self.props.iter().any(|prop| prop.flattens(doll, p))
        };
        let cover = Cover {
            hidden: &hidden,
            fur: &fur,
            flat: &flat,
            tufts,
        };
        doll.sew(mesh, &cover, near)
    }

    fn rest(&self, near: bool) -> Goods {
        let mut goods = Goods::default();
        for (i, drape) in self.drapes.iter().enumerate() {
            let over = self.drapes.get(i + 1..).unwrap_or_default();
            goods.join(drape.weave(self.doll, over, near));
        }
        for prop in self.props {
            prop.sew(self.doll, &mut goods, near);
        }
        let skin = self.doll.pattern.stuff.colour;
        self.doll.mask.sew(&mut goods, skin, near);
        goods
    }

    fn near(&self, cell: f32) -> Goods {
        let rest = self.rest(true);
        let most = NEAR - float(rest.triangles());
        let tufts = whole(most * 0.5, TUFTS[0]);
        let (mut cell, mut power) = (cell, 0.62);
        let (mut goods, mut fixed) = self.fine(cell, tufts);
        for _ in 0..REFITS {
            let all = float(goods.triangles());
            if all <= most {
                break;
            }
            let room = (most - NEAR * 0.03 - fixed).max(NEAR * 0.2);
            let cut = (all - fixed).max(room);
            let coarser = (cut / room).powf(power).max(1.02);
            cell *= coarser;
            (goods, fixed) = self.fine(cell, tufts);
            let left = (float(goods.triangles()) - fixed).max(1.0);
            let least = coarser.ln() / 1.5;
            power = (coarser.ln() / (cut / left).ln().max(least)).max(0.5);
        }
        goods.join(rest);
        goods
    }

    fn fine(&self, cell: f32, tufts: usize) -> (Goods, f32) {
        let coarser = cell * (1.0 + 0.032 * float(self.worn.len()));
        let doll = &self.doll.stout(coarser);
        std::thread::scope(|scope| {
            let cut = |slot| scope.spawn(move || doll.cut_out(self.worn, slot, coarser, true));
            let cuts: Vec<_> = (0..self.worn.len()).map(cut).collect();
            let (mut goods, sewn_on) = self.body(doll, doll.fine(cell), true, tufts);
            for cut in cuts {
                goods.join(cut.join().unwrap_or_default());
            }
            (goods, float(sewn_on))
        })
    }

    fn far(&self, coarse: &MeshData) -> Goods {
        let cell = self.doll.far_cell(coarse);
        let coarser = cell * (1.1 + 0.038 * float(self.worn.len()));
        let doll = self.doll.stout(coarser);
        let (mut goods, _) = self.body(&doll, doll.coarse(cell), false, TUFTS[1]);
        for slot in 0..self.worn.len() {
            goods.join(doll.cut_out(self.worn, slot, coarser, false));
        }
        goods.join(self.rest(false));
        goods
    }
}

impl Sewn {
    /// Bakes and sews `pattern` bare. The same input gives the same bytes.
    #[must_use]
    pub fn new(pattern: &Pattern) -> Self {
        Self::dressed(pattern, &Outfit::default())
    }

    /// Bakes and sews `pattern` wearing `outfit`, each garment cut from the body's own surface.
    #[must_use]
    pub fn dressed(pattern: &Pattern, outfit: &Outfit) -> Self {
        let mut worn: Vec<Garment> = Vec::new();
        for garment in &outfit.garments {
            worn.push(garment.cleaned().over(&worn));
        }
        let doll = Doll::new(&roomy(pattern, &worn));
        let mut drapes: Vec<Drape> = Vec::new();
        let shares = columns(&worn, (MOST - BODY - FACE) / ROWS);
        for (garment, &share) in worn.iter().zip(&shares).filter(|(_, share)| **share > 0) {
            let first = BODY + FACE + drapes.iter().map(Drape::joints).sum::<usize>();
            drapes.extend(Drape::new(&doll, garment, share, first));
        }
        let given = outfit.garments.iter().zip(&shares);
        let unhung = given.filter(|(garment, share)| garment.hangs() && **share == 0);
        let coarse = doll.coarse(COARSE * doll.field.unit);
        let cell = doll.fine_cell(&coarse) * (1.0 + 0.012 * float(worn.len()));
        let sewing = Sewing {
            doll: &doll,
            worn: &worn,
            drapes: &drapes,
            props: &outfit.props,
        };
        let (near, far) = std::thread::scope(|scope| {
            let near = scope.spawn(|| sewing.near(cell));
            let far = sewing.far(&coarse);
            (near.join().unwrap_or_default(), far)
        });
        Self {
            near: finished(near, doll.field.unit, true),
            far: finished(plain(far, pattern.stuff.fabric), doll.field.unit, false),
            unhung: unhung.map(|(garment, _)| *garment).collect(),
            drapes,
            doll,
        }
    }

    /// The innermost garments whose hanging cloth was left off, if the outfit hangs more than nine at once.
    #[must_use]
    pub fn unhung(&self) -> &[Garment] {
        &self.unhung
    }

    /// The meshes to draw close by, or far away, one a fabric. Both bend by the same palette.
    #[must_use]
    pub fn meshes(&self, near: bool) -> &[SewnMesh] {
        if near { &self.near } else { &self.far }
    }

    /// How tall the bare toy stands, to the top of its ears or whatever stands higher.
    #[must_use]
    pub fn height(&self) -> f32 {
        self.doll.field.top()
    }

    /// How high its eyes stand.
    #[must_use]
    pub fn eye_height(&self) -> f32 {
        self.doll.mask.eye.at.y
    }

    /// The joints' motions from the rest pose to `pose`, for every mesh of this toy.
    #[must_use]
    pub fn palette(&self, pose: &PlushRigPose, look: &Look) -> Vec<Mat4> {
        self.posed(pose, look, 3)
    }

    /// As [`Sewn::palette`] for a toy far away: its clothes settle once instead of three times, at about half the cost.
    #[must_use]
    pub fn far_palette(&self, pose: &PlushRigPose, look: &Look) -> Vec<Mat4> {
        self.posed(pose, look, 1)
    }

    fn posed(&self, pose: &PlushRigPose, look: &Look, rounds: u8) -> Vec<Mat4> {
        let frames = Frames::of(&self.doll.pattern, pose, look);
        let mut palette = frames.palette(&self.doll.rest);
        let head = palette.get(joint(Bone::Head, false)).copied();
        palette.truncate(BODY);
        palette.extend(self.doll.mask.palette(head.unwrap_or(Mat4::IDENTITY), look));
        for drape in &self.drapes {
            palette.extend(drape.hang(&self.doll, &frames, &palette, rounds));
        }
        palette
    }
}

fn roomy(pattern: &Pattern, worn: &[Garment]) -> Pattern {
    let mut own = pattern.clone();
    if worn.iter().any(|garment| garment.dresses(Bone::Hips)) {
        let by = own.skull().x * 0.13;
        own.wing += Vec3::new(by, 0.0, -by);
        own.wing_out += 0.27;
    }
    own
}

fn plain(goods: Goods, body: Fabric) -> Goods {
    let far = |fabric: Fabric| fabric.weave().far;
    let hard = |fabric: Fabric| matches!(fabric.weave().shine, Shine::Hard { .. });
    let soft = if far(body) { body } else { Fabric::FELT };
    let shiny = goods
        .by
        .keys()
        .copied()
        .find(|own| far(*own) && *own != Fabric::GLOSS && hard(*own));
    let mut out = Goods::default();
    for (fabric, mut mesh) in goods.by {
        if fabric != soft {
            mesh.fur.fill(0.0);
        }
        let cloth = if fabric == soft { soft } else { Fabric::FELT };
        let to = shiny.filter(|_| hard(fabric)).unwrap_or(cloth);
        out.join(Goods {
            by: BTreeMap::from([(to, mesh)]),
        });
    }
    out
}

fn finished(goods: Goods, unit: f32, near: bool) -> Vec<SewnMesh> {
    let meshes = goods
        .by
        .into_values()
        .filter(|mesh| !mesh.indices.is_empty());
    meshes
        .map(|mut mesh| {
            mesh.coat = mesh.fabric.coat(unit, near).map(|coat| {
                let roots = coat.roots(&mesh.vertices, &mesh.indices, &mesh.fur);
                (coat, roots)
            });
            mesh
        })
        .collect()
}
