use std::collections::BTreeMap;

use loom_render::{Device, Hemisphere, Material, MaterialId, PbrSurface, Rim, Stylised, Triplanar};

use super::weave::{Fabric, Shine};

const LIGHT: Hemisphere = Hemisphere {
    warm: [1.12, 1.05, 0.96],
    cool: [0.74, 0.70, 0.74],
};

/// The fabrics one device holds, each uploaded once when a toy first needs it and shared by all.
#[derive(Clone, Debug, Default)]
pub struct Fabrics {
    ids: BTreeMap<Fabric, MaterialId>,
}

impl Fabrics {
    /// This fabric's material, made now if it is new.
    pub fn of(&mut self, device: &mut Device, fabric: Fabric) -> MaterialId {
        let made = || upload(device, fabric);
        *self.ids.entry(fabric).or_insert_with(made)
    }

    /// Uses a host's own material for a fabric.
    pub fn set(&mut self, fabric: Fabric, material: MaterialId) {
        self.ids.insert(fabric, material);
    }
}

fn upload(device: &mut Device, fabric: Fabric) -> MaterialId {
    let (weave, relief) = (fabric.weave(), fabric.relief());
    let fibre = device.texture(&relief.rgba, relief.size);
    let (sheen, roughness, rim) = match weave.shine {
        Shine::Soft {
            sheen,
            roughness,
            rim,
        } => (sheen, roughness, rim),
        Shine::Hard {
            roughness,
            metallic,
            bump,
        } => {
            return device.surface(&PbrSurface {
                colour: [1.0; 3],
                roughness,
                metallic,
                emissive: [0.0; 3],
                texture: fibre,
                world_tiles: 0.0,
                bump,
                hemisphere: Some(LIGHT),
            });
        }
    };
    let tiles = weave.tiles;
    device.material(&Material {
        colour: [1.0; 3],
        sheen: [sheen; 3],
        roughness,
        fuzz: 0.5,
        fibre,
        stylised: Stylised {
            wrap: Some(0.45),
            hemisphere: Some(LIGHT),
            rim: Some(Rim {
                colour: [1.0, 0.94, 0.86],
                strength: rim,
            }),
            triplanar: weave.gauge.is_none().then_some(Triplanar { tiles }),
        },
    })
}
