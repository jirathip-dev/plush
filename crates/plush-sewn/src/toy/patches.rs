use loom_render::{Device, Dressed, Figure, Instance, Skin, Vec3, Vertex};

use super::Toy;
use super::cut::Cut;
use super::draw::Drawn;
use super::follow::{Bent, Follower};
use super::hull::ANCHORS;
use crate::count::index;

/// A follower's own meshes on a device, beside those of its [`Toy`]. Many characters that follow one motion share them.
#[derive(Clone, Debug)]
pub struct Patches {
    near: bool,
    cloths: Vec<Vec<Drawn>>,
}

fn anchored(cut: &Cut) -> (Vec<Vertex>, Vec<Skin>) {
    let still = Vertex {
        at: [0.0; 3],
        normal: Vec3::Y.to_array(),
        uv: [0.0; 2],
        colour: [255; 4],
    };
    let first = index(cut.joints());
    let anchors = (first..).take(ANCHORS);
    let anchors = anchors.map(|joint| Skin::rigid(u8::try_from(joint).unwrap_or(0)));
    let (mut vertices, mut skins) = (cut.vertices.clone(), cut.skins.clone());
    vertices.extend([still; ANCHORS]);
    skins.extend(anchors);
    (vertices, skins)
}

impl Follower {
    /// Uploads what the frames need more than `toy`, this toy on the device.
    pub fn upload(&self, device: &mut Device, toy: &Toy) -> Patches {
        let whole = toy.drawn(self.near);
        let cloths = self.cloths.iter().zip(whole).map(|(own, whole)| {
            let cuts = own.cuts.iter().map(|cut| {
                let (vertices, skins) = anchored(cut);
                let coat = cut.coat.as_ref();
                Drawn {
                    mesh: device.skinned_mesh(&vertices, &skins, &cut.indices),
                    material: whole.material,
                    coat: coat.map(|(coat, roots)| device.coat(coat, roots)),
                }
            });
            cuts.collect()
        });
        Patches {
            cloths: cloths.collect(),
            near: self.near,
        }
    }
}

impl Patches {
    /// What loom draws for one character that follows a motion: `bent` from [`Follower::bent`], `at` its place and tint. A frame with no dent draws the very figures of [`Toy::figures`].
    #[must_use]
    pub fn figures(&self, toy: &Toy, bent: &Bent, at: Instance) -> Vec<Dressed> {
        let figure = |drawn: &Drawn, palette: &[_]| {
            let figure = Figure {
                mesh: drawn.mesh,
                material: drawn.material,
                at,
                palette: palette.to_vec(),
                coat: drawn.coat,
            };
            figure.worn(bent.worn.iter().copied())
        };
        let mut all = Vec::new();
        for (i, whole) in toy.drawn(self.near).iter().enumerate() {
            let own = self.cloths.get(i).zip(bent.cuts.get(i));
            match own.filter(|(cuts, _)| !cuts.is_empty()) {
                Some((cuts, joints)) => {
                    let own = cuts.iter().zip(joints);
                    all.extend(own.map(|(cut, joints)| figure(cut, joints)));
                }
                None => all.push(figure(whole, &bent.palette)),
            }
        }
        all
    }

    /// Gives them back to the device. The toy keeps its own.
    pub fn free(self, device: &mut Device) {
        for drawn in self.cloths.into_iter().flatten() {
            drawn.free(device);
        }
    }
}
