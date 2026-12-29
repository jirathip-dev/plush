use loom_render::{CoatId, Device, Figure, Instance, Mat4, MaterialId, MeshId};

use crate::needle::goods::SewnMesh;
use crate::stuff::Fabrics;
use crate::toy::Sewn;

#[derive(Clone, Copy, Debug)]
pub(super) struct Drawn {
    pub(super) mesh: MeshId,
    pub(super) material: MaterialId,
    pub(super) coat: Option<CoatId>,
}

impl Drawn {
    pub(super) fn free(self, device: &mut Device) {
        device.free(self.mesh);
        if let Some(coat) = self.coat {
            device.free_coat(coat);
        }
    }
}

/// A sewn toy on a device. Many characters of one pattern and outfit share it.
#[derive(Clone, Debug)]
pub struct Toy {
    near: Vec<Drawn>,
    far: Vec<Drawn>,
}

impl Sewn {
    /// Uploads the toy's meshes and coats.
    pub fn upload(&self, device: &mut Device, fabrics: &mut Fabrics) -> Toy {
        let mut drawn = |meshes: &[SewnMesh]| {
            let one = |mesh: &SewnMesh| Drawn {
                mesh: device.skinned_mesh(&mesh.vertices, &mesh.skins, &mesh.indices),
                material: fabrics.of(device, mesh.fabric),
                coat: mesh
                    .coat
                    .as_ref()
                    .map(|(coat, roots)| device.coat(coat, roots)),
            };
            meshes.iter().map(one).collect()
        };
        Toy {
            near: drawn(self.meshes(true)),
            far: drawn(self.meshes(false)),
        }
    }
}

impl Toy {
    /// What loom draws for one character: `palette` from [`Sewn::palette`], `at` its place and tint.
    pub fn figures<'a>(
        &'a self,
        palette: &'a [Mat4],
        at: Instance,
        near: bool,
    ) -> impl Iterator<Item = Figure> + 'a {
        self.drawn(near).iter().map(move |drawn| Figure {
            mesh: drawn.mesh,
            material: drawn.material,
            at,
            palette: palette.to_vec(),
            coat: drawn.coat,
        })
    }

    pub(super) fn drawn(&self, near: bool) -> &[Drawn] {
        if near { &self.near } else { &self.far }
    }

    /// Gives the toy's meshes and coats back to the device.
    pub fn free(self, device: &mut Device) {
        for drawn in self.near.into_iter().chain(self.far) {
            drawn.free(device);
        }
    }
}
