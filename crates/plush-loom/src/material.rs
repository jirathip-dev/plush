use loom_render::{Hemisphere, Material, Rim, Stylised, TextureId, Triplanar};
use plushspec::Surface;

const WARM: [f32; 3] = [0.9, 0.82, 0.72];
const COOL: [f32; 3] = [0.62, 0.52, 0.5];
const RIM: Rim = Rim {
    colour: [1.0, 0.9, 0.74],
    strength: 0.5,
};
const TILES: f32 = 9.0;
const FUZZ: f32 = 0.5;

/// The loom material for a plush surface: fleece with the plush terms on, a hard one plain PBR.
#[must_use]
pub fn material(surface: &Surface, fibre: TextureId) -> Material {
    let fleece = surface.sheen > 0.0;
    Material {
        colour: [1.0; 3],
        sheen: [surface.sheen; 3],
        roughness: (2.0 / (surface.gloss.max(0.0) + 2.0)).sqrt(),
        fuzz: FUZZ,
        fibre,
        stylised: if fleece {
            Stylised {
                wrap: Some(surface.wrap),
                hemisphere: Some(Hemisphere {
                    warm: WARM,
                    cool: COOL,
                }),
                rim: Some(RIM),
                triplanar: Some(Triplanar { tiles: TILES }),
            }
        } else {
            Stylised::default()
        },
    }
}

pub(crate) fn mean(paint: impl Iterator<Item = Surface>) -> Surface {
    let mut sum = [0.0_f32; 7];
    let mut count = 0.0_f32;
    for s in paint {
        let [r, g, b] = s.alb;
        for (total, value) in sum
            .iter_mut()
            .zip([r, g, b, s.spec, s.gloss, s.wrap, s.sheen])
        {
            *total += value;
        }
        count += 1.0;
    }
    let [r, g, b, spec, gloss, wrap, sheen] = sum.map(|total| total / count.max(1.0));
    Surface {
        alb: [r, g, b],
        spec,
        gloss,
        wrap,
        sheen,
        emit: [0.0; 3],
    }
}
